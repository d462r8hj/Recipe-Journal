//! Sample recipes for the in-memory example library (used by `--screenshot`).

use crate::recipe::Recipe;

fn make(name: &str, cats: &[&str], rating: i64, fav: bool, meta: [&str; 4], ingredients: &str, directions: &str, notes: &str, created: &str) -> Recipe {
    let mut r = Recipe::new_empty();
    r.name = name.into();
    r.categories = cats.iter().map(|s| s.to_string()).collect();
    r.rating = rating;
    r.on_favorites = fav;
    r.servings = meta[0].into();
    r.prep_time = meta[1].into();
    r.cook_time = meta[2].into();
    r.difficulty = meta[3].into();
    r.ingredients = ingredients.into();
    r.directions = directions.into();
    r.notes = notes.into();
    r.created = created.into();
    r.touch_hash();
    r
}

pub fn recipes() -> Vec<Recipe> {
    vec![
        make(
            "Apfelkuchen vom Blech",
            &["Backen", "Dessert"],
            5,
            true,
            ["12 Stücke", "25 Min.", "40 Min.", "Einfach"],
            "Teig:\n250 g Mehl\n125 g Butter\n100 g Zucker\n2 Eier\n1 Pck. Backpulver\n\nBelag:\n1 kg Äpfel\n1 TL Zimt\n2 EL Mandelblättchen",
            "Butter, Zucker und Eier schaumig rühren, Mehl und Backpulver unterheben.\nTeig auf ein gefettetes Blech streichen.\nÄpfel schälen, in Spalten schneiden und auf dem Teig verteilen.\nMit Zimt und Mandeln bestreuen und bei 180 °C etwa 40 Minuten backen.",
            "Schmeckt lauwarm mit Sahne am besten.",
            "2026-10-02 15:10:00",
        ),
        make(
            "Gemüse-Linsensuppe",
            &["Suppen"],
            4,
            false,
            ["4", "15 Min.", "35 Min.", "Einfach"],
            "200 g rote Linsen\n1 Zwiebel\n2 Karotten\n1 Stange Lauch\n1 l Gemüsebrühe\n1 TL Kreuzkümmel\nSalz, Pfeffer",
            "Zwiebel und Gemüse klein schneiden und in etwas Öl andünsten.\nLinsen und Brühe dazugeben und etwa 20 Minuten köcheln lassen.\nMit Kreuzkümmel, Salz und Pfeffer abschmecken.",
            "",
            "2026-11-12 18:30:00",
        ),
        make(
            "Grießklößchen",
            &["Suppeneinlage"],
            4,
            true,
            ["4", "10 Min.", "15 Min.", "Einfach"],
            "250 ml Milch\n20 g Butter\n100 g Weichweizengrieß\n1 Ei\nSalz\nMuskatnuss",
            "1. Milch mit Butter und einer Prise Salz aufkochen.\n2. Grieß einrühren und so lange rühren, bis sich ein Kloß vom Topfboden löst.\n3. Etwas abkühlen lassen, dann das Ei unterrühren und mit Muskat würzen.\n4. Mit zwei Teelöffeln Klößchen abstechen und in siedender Brühe etwa 10 Minuten gar ziehen lassen.",
            "Die Brühe darf nur leicht sieden, sonst zerfallen die Klößchen.",
            "2026-11-20 12:00:00",
        ),
        make(
            "Ofengemüse mit Feta",
            &["Hauptgericht", "Vegetarisch"],
            3,
            false,
            ["2", "15 Min.", "30 Min.", "Einfach"],
            "1 Paprika\n1 Zucchini\n300 g Kartoffeln\n1 rote Zwiebel\n200 g Feta\n3 EL Olivenöl\n1 TL Rosmarin",
            "Ofen auf 200 °C vorheizen.\nGemüse in mundgerechte Stücke schneiden, mit Öl und Rosmarin mischen.\nAuf einem Blech 20 Minuten rösten, dann den Feta darüberbröseln und weitere 10 Minuten backen.",
            "",
            "2026-09-14 19:45:00",
        ),
        make(
            "Pfannkuchen",
            &["Frühstück"],
            5,
            false,
            ["8 Stück", "5 Min.", "20 Min.", "Einfach"],
            "200 g Mehl\n3 Eier\n400 ml Milch\n1 Prise Salz\nButter zum Ausbacken",
            "Alle Zutaten zu einem glatten Teig verrühren und 10 Minuten ruhen lassen.\nIn einer heißen Pfanne mit etwas Butter dünne Pfannkuchen ausbacken.",
            "",
            "2026-08-01 08:20:00",
        ),
        make(
            "Spaghetti mit Knoblauch und Öl",
            &["Hauptgericht", "Schnell"],
            4,
            false,
            ["2", "5 Min.", "12 Min.", "Einfach"],
            "250 g Spaghetti\n4 Zehen Knoblauch\n1 getrocknete Chili\n5 EL Olivenöl\nPetersilie, gehackt",
            "Spaghetti in Salzwasser bissfest kochen.\nKnoblauch in Scheiben schneiden und mit der Chili im Öl sanft goldgelb braten.\nNudeln abgießen, mit dem Öl und der Petersilie vermengen.",
            "",
            "2026-11-25 20:05:00",
        ),
    ]
}

/// Sample shopping list, pantry, meal plan and menu for the demo cookbook.
pub fn fill_docs(docs: &mut crate::docs::Docs, lib: &crate::library::Library) {
    use crate::docs::*;
    use crate::recipe::new_uid;
    let item = |name: &str, q: &str, checked: bool, recipe: &str| GroceryItem {
        id: new_uid(),
        name: name.into(),
        quantity: q.into(),
        aisle: crate::text::aisle_for(name).into(),
        checked,
        recipe: recipe.into(),
    };
    if let Some(list) = docs.groceries.first_mut() {
        list.items = vec![
            item("Äpfel", "1 kg", false, "Apfelkuchen vom Blech"),
            item("Butter", "125 g", false, "Apfelkuchen vom Blech"),
            item("Eier", "2", true, "Apfelkuchen vom Blech"),
            item("Mandelblättchen", "2 EL", false, "Apfelkuchen vom Blech"),
            item("rote Linsen", "200 g", false, "Gemüse-Linsensuppe"),
            item("Lauch", "1 Stange", false, "Gemüse-Linsensuppe"),
            item("Kaffee", "", false, ""),
        ];
    }
    let pantry = |name: &str, q: &str, expires: &str| PantryItem {
        id: new_uid(),
        name: name.into(),
        quantity: q.into(),
        aisle: crate::text::aisle_for(name).into(),
        expires: expires.into(),
        in_stock: true,
    };
    docs.pantry = vec![
        pantry("Mehl", "1 kg", ""),
        pantry("Zucker", "500 g", ""),
        pantry("Salz", "", ""),
        pantry("Olivenöl", "1 Flasche", ""),
        pantry("Milch", "1 l", "2026-12-03"),
    ];
    let find = |n: &str| lib.entries.iter().find(|e| e.recipe.name.starts_with(n)).map(|e| e.recipe.clone());
    let today = chrono::Local::now().date_naive();
    let monday = today - chrono::Duration::days(chrono::Datelike::weekday(&today).num_days_from_monday() as i64);
    let plan = [("Pfannkuchen", 0, 0), ("Gemüse", 0, 2), ("Spaghetti", 1, 2), ("Ofengemüse", 3, 2), ("Apfelkuchen", 5, 3)];
    docs.meals = plan
        .iter()
        .filter_map(|(n, d, slot)| {
            find(n).map(|r| Meal {
                id: new_uid(),
                date: (monday + chrono::Duration::days(*d)).format("%Y-%m-%d").to_string(),
                slot: *slot,
                recipe_uid: r.uid.clone(),
                name: r.name.clone(),
            })
        })
        .collect();
    let menu: Vec<String> = ["Gemüse", "Ofengemüse", "Apfelkuchen"].iter().filter_map(|n| find(n).map(|r| r.uid)).collect();
    docs.menus = vec![Menu { id: new_uid(), name: "Sonntagsessen".into(), notes: "Suppe, Hauptgang, Kuchen".into(), recipe_uids: menu }];
    docs.settings.pinned = find("Grieß").map(|r| vec![r.uid]).unwrap_or_default();
}
