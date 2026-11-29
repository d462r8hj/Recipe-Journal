//! Text helpers shared by every front end: quantities, scaling, timers, aisles.

use serde::Serialize;

const UNITS: [&str; 40] = [
    "g", "kg", "mg", "ml", "l", "cl", "dl", "el", "tl", "esslöffel", "teelöffel", "prise", "prisen", "stück", "stk",
    "stk.", "pck", "pck.", "päckchen", "dose", "dosen", "becher", "bund", "zehe", "zehen", "tasse", "tassen", "msp",
    "msp.", "scheiben", "scheibe", "cup", "cups", "tbsp", "tsp", "oz", "lb", "glas", "handvoll", "liter",
];

fn is_fraction_char(c: char) -> bool {
    "½¼¾⅓⅔⅛".contains(c)
}

fn is_num_word(w: &str) -> bool {
    !w.is_empty()
        && w.chars().all(|c| c.is_ascii_digit() || ",./-–".contains(c) || is_fraction_char(c))
        && w.chars().any(|c| c.is_ascii_digit() || is_fraction_char(c))
}

/// "120 g Rindermark" -> ("120 g", "Rindermark"). No number -> ("", line).
pub fn split_quantity(line: &str) -> (&str, &str) {
    let mut end = 0;
    let mut seen_num = false;
    let mut pos = 0;
    for w in line.split_whitespace().take(4) {
        let start = line[pos..].find(w).map(|o| o + pos).unwrap_or(pos);
        let w_end = start + w.len();
        pos = w_end;
        if is_num_word(w) {
            seen_num = true;
            end = w_end;
        } else if seen_num && UNITS.contains(&w.to_lowercase().as_str()) {
            end = w_end;
            break;
        } else {
            break;
        }
    }
    if !seen_num {
        return ("", line);
    }
    (line[..end].trim(), line[end..].trim())
}

fn parse_number(s: &str) -> Option<f64> {
    let s = s.trim();
    let frac = |c: char| match c {
        '½' => Some(0.5),
        '¼' => Some(0.25),
        '¾' => Some(0.75),
        '⅓' => Some(1.0 / 3.0),
        '⅔' => Some(2.0 / 3.0),
        '⅛' => Some(0.125),
        _ => None,
    };
    if let Some(v) = s.chars().next().and_then(frac).filter(|_| s.chars().count() == 1) {
        return Some(v);
    }
    // "1½"
    if let Some(last) = s.chars().last().and_then(frac) {
        let head: String = s.chars().take(s.chars().count() - 1).collect();
        if let Ok(h) = head.replace(',', ".").parse::<f64>() {
            return Some(h + last);
        }
    }
    if let Some((a, b)) = s.split_once('/') {
        let (a, b) = (a.parse::<f64>().ok()?, b.parse::<f64>().ok()?);
        return (b != 0.0).then_some(a / b);
    }
    s.replace(',', ".").parse::<f64>().ok()
}

fn format_number(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    let whole = r.trunc();
    let rest = r - whole;
    let pretty = |w: f64, s: &str| if w == 0.0 { s.to_string() } else { format!("{w}{s}") };
    if (rest - 0.5).abs() < 0.01 {
        return pretty(whole, "½");
    }
    if (rest - 0.25).abs() < 0.01 {
        return pretty(whole, "¼");
    }
    if (rest - 0.75).abs() < 0.01 {
        return pretty(whole, "¾");
    }
    if rest.abs() < 0.01 {
        return format!("{}", whole as i64);
    }
    format!("{r}").replace('.', ",")
}

/// Multiply the leading amount of an ingredient line ("2-3 Eier" x2 -> "4-6 Eier").
pub fn scale_line(line: &str, factor: f64) -> String {
    if (factor - 1.0).abs() < 1e-9 {
        return line.to_string();
    }
    let (qty, rest) = split_quantity(line);
    if qty.is_empty() {
        return line.to_string();
    }
    let mut words: Vec<String> = Vec::new();
    for w in qty.split_whitespace() {
        if is_num_word(w) {
            let parts: Vec<String> = w
                .split(['-', '–'])
                .map(|p| parse_number(p).map(|v| format_number(v * factor)).unwrap_or_else(|| p.to_string()))
                .collect();
            words.push(parts.join("-"));
        } else {
            words.push(w.to_string());
        }
    }
    format!("{} {}", words.join(" "), rest).trim().to_string()
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct TimerHint {
    /// The words in the text, e.g. "10-15 Min."
    pub label: String,
    /// Seconds for the timer (upper value of a range).
    pub seconds: u64,
}

/// Find cooking times in a step: "ca. 10-15 Min.", "1 Stunde", "20 Minuten", "1 ½ Std.".
pub fn find_timers(text: &str) -> Vec<TimerHint> {
    let lower = text.to_lowercase();
    let chars: Vec<(usize, char)> = lower.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (start, c) = chars[i];
        if !(c.is_ascii_digit() || is_fraction_char(c)) || (i > 0 && chars[i - 1].1.is_alphanumeric()) {
            i += 1;
            continue;
        }
        // number or range
        let mut j = i;
        while j < chars.len() && (chars[j].1.is_ascii_digit() || ",.-– ½¼¾".contains(chars[j].1)) {
            j += 1;
        }
        let num_end = if j < chars.len() { chars[j].0 } else { lower.len() };
        let numbers = lower[start..num_end].trim();
        let after = &lower[num_end..];
        let units: [(&str, u64); 12] = [
            ("stunden", 3600),
            ("stunde", 3600),
            ("std.", 3600),
            ("std", 3600),
            ("hours", 3600),
            ("hour", 3600),
            ("minuten", 60),
            ("minute", 60),
            ("min.", 60),
            ("min", 60),
            ("sekunden", 1),
            ("sek", 1),
        ];
        let found = units.iter().find(|(u, _)| after.starts_with(u));
        if let Some((u, mult)) = found {
            let upper = numbers.split(['-', '–']).filter_map(|p| parse_number(p.trim())).fold(0.0, f64::max);
            if upper > 0.0 {
                let end = num_end + u.len();
                let label = text.get(start..end).unwrap_or(&lower[start..end]).trim().to_string();
                out.push(TimerHint { label, seconds: (upper * *mult as f64).round() as u64 });
            }
            // skip past the unit
            while i < chars.len() && chars[i].0 < num_end + u.len() {
                i += 1;
            }
            continue;
        }
        i = j.max(i + 1);
    }
    out
}

/// ISO 8601 duration from web recipes ("PT1H30M") -> "1 Std. 30 Min."
pub fn iso_duration(s: &str) -> String {
    let s = s.trim();
    if !s.starts_with('P') {
        return s.to_string();
    }
    let (mut h, mut m, mut num) = (0u64, 0u64, String::new());
    let mut days = 0u64;
    for c in s.chars().skip(1) {
        match c {
            '0'..='9' | '.' => num.push(c),
            'D' => {
                days = num.parse::<f64>().unwrap_or(0.0) as u64;
                num.clear()
            }
            'H' => {
                h = num.parse::<f64>().unwrap_or(0.0) as u64;
                num.clear()
            }
            'M' => {
                m = num.parse::<f64>().unwrap_or(0.0) as u64;
                num.clear()
            }
            _ => num.clear(),
        }
    }
    h += days * 24;
    h += m / 60;
    m %= 60;
    match (h, m) {
        (0, 0) => String::new(),
        (0, m) => format!("{m} Min."),
        (h, 0) => format!("{h} Std."),
        (h, m) => format!("{h} Std. {m} Min."),
    }
}

pub const AISLES: [&str; 11] = [
    "Obst & Gemüse",
    "Brot & Backwaren",
    "Milchprodukte & Eier",
    "Fleisch & Fisch",
    "Backen",
    "Nudeln, Reis & Getreide",
    "Gewürze & Öle",
    "Konserven & Saucen",
    "Tiefkühl",
    "Getränke",
    "Sonstiges",
];

/// Best guess of the supermarket aisle for an ingredient name.
pub fn aisle_for(name: &str) -> &'static str {
    let n = name.to_lowercase();
    if n.contains("pulver") && !n.contains("back") {
        return AISLES[6];
    }
    let table: [(&[&str], usize); 10] = [
        (&["apfel", "äpfel", "zwiebel", "karotte", "möhre", "kartoffel", "tomate", "paprika", "zucchini", "lauch",
           "knoblauch", "salat", "gurke", "zitrone", "limette", "banane", "beere", "petersilie", "schnittlauch",
           "basilikum", "kräuter", "spinat", "kohl", "pilz", "champignon", "sellerie", "ingwer", "chili", "avocado",
           "orange", "birne", "kürbis", "aubergine", "rosmarin", "thymian", "dill", "minze", "koriander"], 0),
        (&["brötchen", "brot", "toast", "semmelbrösel", "paniermehl", "baguette", "tortilla"], 1),
        (&["milch", "sahne", "butter", "käse", "feta", "joghurt", "quark", "ei", "eier", "eigelb", "eiweiß",
           "schmand", "crème", "mozzarella", "parmesan", "frischkäse"], 2),
        (&["fleisch", "hack", "huhn", "hähnchen", "rind", "schwein", "speck", "schinken", "wurst", "lachs", "fisch",
           "garnele", "pute", "lamm", "kalb"], 3),
        (&["mehl", "zucker", "backpulver", "hefe", "vanille", "kakao", "schokolade", "mandel", "nuss", "nüsse",
           "puderzucker", "stärke", "gelatine", "rosinen"], 4),
        (&["nudel", "spaghetti", "pasta", "reis", "grieß", "linsen", "haferflocken", "couscous", "bulgur", "quinoa",
           "bohnen", "kichererbsen"], 5),
        (&["salz", "pfeffer", "muskat", "zimt", "kreuzkümmel", "curry", "öl", "essig", "senf", "paprikapulver",
           "oregano", "lorbeer", "brühe", "gewürz"], 6),
        (&["dose", "passiert", "tomatenmark", "ketchup", "sauce", "soße", "mayonnaise", "honig", "marmelade",
           "sojasauce", "kokosmilch"], 7),
        (&["tiefkühl", "tk-", "gefroren", "erbsen", "eis"], 8),
        (&["wasser", "wein", "bier", "saft", "kaffee", "tee"], 9),
    ];
    for (words, idx) in table {
        if words.iter().any(|w| {
            if w.len() <= 3 {
                n.split(|c: char| !c.is_alphanumeric()).any(|t| t == *w)
            } else {
                n.contains(w)
            }
        }) {
            return AISLES[idx];
        }
    }
    AISLES[10]
}

/// One line of the directions, numbered for the cooking view.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Step {
    /// 1, 2, 3 … (0 for headings).
    pub number: usize,
    pub text: String,
    pub heading: bool,
}

/// Split directions into numbered steps. Headings like "Teig:" are kept apart and not
/// counted; "1." / "2)" prefixes are dropped because the steps are numbered here.
pub fn cooking_steps(directions: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let mut n = 0;
    for raw in directions.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if is_heading(line) {
            out.push(Step { number: 0, text: line.trim_end_matches(':').trim().to_string(), heading: true });
            continue;
        }
        let digits = line.chars().take_while(|c| c.is_ascii_digit()).count();
        let mut text = line;
        if (1..=2).contains(&digits) {
            let rest = &line[digits..];
            if let Some(r) = rest.strip_prefix('.').or_else(|| rest.strip_prefix(')')) {
                text = r.trim_start();
            }
        }
        n += 1;
        out.push(Step { number: n, text: text.to_string(), heading: false });
    }
    out
}

/// Lines of an ingredient list that are headings ("Teig:").
pub fn is_heading(line: &str) -> bool {
    let l = line.trim();
    l.ends_with(':') && l.chars().count() < 48
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantities_and_scaling() {
        assert_eq!(split_quantity("120 g Rindermark"), ("120 g", "Rindermark"));
        assert_eq!(scale_line("2-3 Eier", 2.0), "4-6 Eier");
        assert_eq!(scale_line("1 Pck. Backpulver", 0.5), "½ Pck. Backpulver");
        assert_eq!(scale_line("Salz", 3.0), "Salz");
    }

    #[test]
    fn timers() {
        let t = find_timers("Gar ziehen lassen (ca. 10-15 Min., ergänzt) und 1 Stunde ruhen.");
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].seconds, 900);
        assert_eq!(t[1].seconds, 3600);
        assert_eq!(iso_duration("PT1H30M"), "1 Std. 30 Min.");
    }

    #[test]
    fn steps() {
        let s = cooking_steps("Teig:\n1. Mehl sieben.\n\n2) Eier dazu\n10 Minuten ruhen lassen.\n");
        assert_eq!(s.len(), 4);
        assert!(s[0].heading && s[0].text == "Teig" && s[0].number == 0);
        assert_eq!((s[1].number, s[1].text.as_str()), (1, "Mehl sieben."));
        assert_eq!((s[2].number, s[2].text.as_str()), (2, "Eier dazu"));
        // a time at the start is not a step number
        assert_eq!((s[3].number, s[3].text.as_str()), (3, "10 Minuten ruhen lassen."));
    }

    #[test]
    fn aisles() {
        assert_eq!(aisle_for("Zwiebeln"), "Obst & Gemüse");
        assert_eq!(aisle_for("Eier"), "Milchprodukte & Eier");
        assert_eq!(aisle_for("Weizenmehl"), "Backen");
    }
}
