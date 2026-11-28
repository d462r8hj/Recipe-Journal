//! Turn plain text into a recipe draft: text recognised from a camera scan or a
//! photo (OCR) or copied from somewhere. Shared by every front end.

use crate::recipe::Recipe;
use crate::text;

#[derive(PartialEq, Clone, Copy)]
enum Part {
    Head,
    Ingredients,
    Directions,
    Notes,
}

fn section_of(line: &str) -> Option<Part> {
    let l = line.trim().trim_end_matches(':').trim().to_lowercase();
    if l.len() > 30 {
        return None;
    }
    let starts = |keys: &[&str]| keys.iter().any(|k| l == *k || l.starts_with(&format!("{k} ")));
    if starts(&["zutaten", "zutat", "ingredients", "einkauf", "für den teig", "für die sauce"]) {
        Some(Part::Ingredients)
    } else if starts(&["zubereitung", "anleitung", "so geht's", "so geht’s", "directions", "instructions", "method", "preparation", "schritte"]) {
        Some(Part::Directions)
    } else if starts(&["tipp", "tipps", "notizen", "notiz", "hinweis", "notes", "tip"]) {
        Some(Part::Notes)
    } else {
        None
    }
}

/// Lines starting with "1." / "2)" / "Schritt 3".
fn step_number(line: &str) -> Option<usize> {
    let l = line.trim_start();
    let l = l.strip_prefix("Schritt ").or_else(|| l.strip_prefix("Step ")).unwrap_or(l);
    let digits: String = l.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() || digits.len() > 2 {
        return None;
    }
    let rest = &l[digits.len()..];
    (rest.starts_with('.') || rest.starts_with(')') || rest.starts_with(':')).then(|| digits.parse().unwrap_or(0))
}

fn looks_like_ingredient(line: &str) -> bool {
    let (q, rest) = text::split_quantity(line);
    let words = line.split_whitespace().count();
    (!q.is_empty() && !rest.is_empty() && words <= 10 && !line.trim_end().ends_with('.'))
        || line.trim_start().starts_with(['•', '-', '–', '*', '·'])
}

fn clean_bullet(line: &str) -> String {
    line.trim().trim_start_matches(['•', '-', '–', '*', '·', '□', '☐']).trim().to_string()
}

/// Best guess of a recipe in free text.
pub fn recipe_from_text(input: &str) -> Recipe {
    let mut r = Recipe::new_empty();
    let lines: Vec<String> = input
        .lines()
        .map(|l| l.replace('\u{00a0}', " ").trim().to_string())
        .collect();
    let mut part = Part::Head;
    let mut saw_sections = false;
    let (mut ing, mut dir, mut notes, mut head) = (Vec::<String>::new(), Vec::<String>::new(), Vec::<String>::new(), Vec::<String>::new());
    for line in &lines {
        if line.is_empty() {
            // paragraph break: next direction text starts a new step
            if part == Part::Directions && dir.last().is_some_and(|l| !l.is_empty()) {
                dir.push(String::new());
            }
            continue;
        }
        if let Some(p) = section_of(line) {
            part = p;
            saw_sections = true;
            continue;
        }
        // "Tipp: …" with text on the same line is a note, wherever it appears
        if let Some((key, rest)) = line.split_once(':') {
            if section_of(key) == Some(Part::Notes) && !rest.trim().is_empty() {
                notes.push(rest.trim().to_string());
                continue;
            }
        }
        let lower = line.to_lowercase();
        // metadata anywhere
        if r.servings.is_empty() {
            for key in ["für ", "portionen", "personen", "servings", "serves "] {
                if lower.contains(key) && line.len() < 40 && line.chars().any(|c| c.is_ascii_digit()) {
                    let digits: String = line.chars().filter(|c| c.is_ascii_digit()).collect();
                    if !digits.is_empty() && (lower.contains("person") || lower.contains("portion") || lower.contains("serv")) {
                        r.servings = digits;
                    }
                }
            }
            if !r.servings.is_empty() && line.len() < 40 && part == Part::Head {
                continue;
            }
        }
        let time_label = |keys: &[&str]| keys.iter().any(|k| lower.starts_with(k)) && !text::find_timers(line).is_empty() && line.len() < 50;
        if time_label(&["arbeitszeit", "vorbereitung", "prep"]) {
            r.prep_time = text::find_timers(line).first().map(|h| h.label.clone()).unwrap_or_default();
            continue;
        }
        if time_label(&["kochzeit", "backzeit", "garzeit", "cook"]) {
            r.cook_time = text::find_timers(line).first().map(|h| h.label.clone()).unwrap_or_default();
            continue;
        }
        if time_label(&["gesamtzeit", "gesamt", "total"]) {
            r.total_time = text::find_timers(line).first().map(|h| h.label.clone()).unwrap_or_default();
            continue;
        }
        match part {
            Part::Head => {
                if r.name.is_empty() {
                    r.name = line.clone();
                } else if !saw_sections && looks_like_ingredient(line) {
                    // no headings at all: ingredient-looking lines go to ingredients
                    part = Part::Ingredients;
                    ing.push(clean_bullet(line));
                } else if !saw_sections && step_number(line).is_some() {
                    part = Part::Directions;
                    dir.push(line.clone());
                } else {
                    head.push(line.clone());
                }
            }
            Part::Ingredients => {
                if !saw_sections || step_number(line).is_none() {
                    if !saw_sections && step_number(line).is_some() {
                        part = Part::Directions;
                        dir.push(line.clone());
                    } else if !saw_sections && !looks_like_ingredient(line) && line.split_whitespace().count() > 8 {
                        part = Part::Directions;
                        dir.push(line.clone());
                    } else {
                        ing.push(clean_bullet(line));
                    }
                } else {
                    part = Part::Directions;
                    dir.push(line.clone());
                }
            }
            Part::Directions => dir.push(line.clone()),
            Part::Notes => notes.push(line.clone()),
        }
    }
    // OCR breaks sentences over lines: join until a step number or paragraph break.
    let mut steps: Vec<String> = Vec::new();
    let mut fresh = true;
    for l in dir {
        if l.is_empty() {
            fresh = true;
            continue;
        }
        let new_step = step_number(&l).is_some() || fresh || steps.last().is_some_and(|s| s.ends_with(':'));
        if new_step {
            steps.push(l.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')', ':']).trim().to_string());
        } else if let Some(last) = steps.last_mut() {
            if last.ends_with('-') {
                last.pop();
                last.push_str(&l);
            } else {
                last.push(' ');
                last.push_str(&l);
            }
        }
        fresh = false;
    }
    // A step that is one long run-on block: split after sentences ending a line.
    r.ingredients = ing.into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
    r.directions = steps.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n");
    let mut n = head;
    n.extend(notes);
    r.notes = n.join("\n");
    if r.name.chars().count() > 80 {
        r.name = r.name.chars().take(80).collect();
    }
    r.normalize();
    r.touch_hash();
    r
}

/// Lines of a scanned shopping list as item names.
pub fn list_items(input: &str) -> Vec<String> {
    input
        .lines()
        .map(clean_bullet)
        .filter(|l| !l.is_empty() && l.chars().any(|c| c.is_alphabetic()) && l.len() < 80)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_headings() {
        let t = "Markklößchen\nFür 4 Personen\nZutaten\n2 Brötchen\n2 Eier\n120 g Rindermark\nSalz\nZubereitung\n1. Brötchen einweichen und\ngut ausdrücken.\n2. Alles verkneten.\n3. Klößchen ca. 10 Min.\ngar ziehen lassen.\nTipp: pro Ei ein Brötchen.";
        let r = recipe_from_text(t);
        assert_eq!(r.name, "Markklößchen");
        assert_eq!(r.servings, "4");
        assert_eq!(r.ingredients, "2 Brötchen\n2 Eier\n120 g Rindermark\nSalz");
        assert_eq!(r.directions, "Brötchen einweichen und gut ausdrücken.\nAlles verkneten.\nKlößchen ca. 10 Min. gar ziehen lassen.");
    }

    #[test]
    fn without_headings() {
        let t = "Pfannkuchen\n200 g Mehl\n3 Eier\n400 ml Milch\nAlle Zutaten zu einem glatten Teig verrühren und kurz ruhen lassen.\n\nIn einer heißen Pfanne dünn ausbacken.";
        let r = recipe_from_text(t);
        assert_eq!(r.ingredients, "200 g Mehl\n3 Eier\n400 ml Milch");
        assert_eq!(r.directions.lines().count(), 2);
    }
}
