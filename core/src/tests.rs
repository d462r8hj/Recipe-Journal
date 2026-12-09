//! End-to-end check of the file handling with a real `.paprikarecipes` file.
//! Set PAPRIKA_SAMPLE to a file path to include it; otherwise a generated one is used.

use crate::library::Library;
use crate::recipe;

#[test]
fn import_save_reload_export() {
    let bytes = match std::env::var("PAPRIKA_SAMPLE") {
        Ok(p) => std::fs::read(p).expect("sample readable"),
        Err(_) => {
            let mut r = recipe::Recipe::new_empty();
            r.name = "Test".into();
            recipe::write_archive(&[&r]).unwrap()
        }
    };
    let imported = recipe::read_any(&bytes).expect("archive parses");
    assert!(!imported.is_empty());

    let dir = std::env::temp_dir().join(format!("rezeptbuch-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut lib = Library::open(dir.clone());
    for r in imported.clone() {
        lib.save(r).unwrap();
    }
    // A second library on the same folder (like another device) sees the same recipes.
    let other = Library::open(dir.clone());
    assert_eq!(other.entries.len(), imported.len());
    for r in &imported {
        let back = other.get(&r.uid).expect("recipe reloaded");
        assert_eq!(
            (&back.name, &back.ingredients, &back.directions, &back.notes, &back.categories, back.rating),
            (&r.name, &r.ingredients, &r.directions, &r.notes, &r.categories, r.rating),
            "fields survive the round trip"
        );
        // stored openly: one folder with recipe.json
        assert!(other.entries.iter().all(|e| e.path.as_ref().is_some_and(|p| p.ends_with("recipe.json"))));
    }
    // Rename -> old file replaced, not duplicated.
    let mut renamed = imported[0].clone();
    renamed.name.push_str(" (neu)");
    lib.save(renamed).unwrap();
    let files = std::fs::read_dir(&dir).unwrap().count();
    assert_eq!(files, imported.len());
    assert!(lib.changed_on_disk() == false);

    // Export again and parse it.
    let refs: Vec<&recipe::Recipe> = lib.entries.iter().map(|e| &e.recipe).collect();
    let out = recipe::write_archive(&refs).unwrap();
    assert_eq!(recipe::read_any(&out).unwrap().len(), imported.len());
    // every open export format reads back
    for f in ["json", "nextcloud", "markdown", "cooklang"] {
        let bytes = crate::formats::export(&refs, crate::formats::ExportFormat::parse(f)).unwrap();
        let ext = crate::formats::ExportFormat::parse(f).ext(refs.len());
        let back = crate::importer::import_bytes_named(&bytes, &format!("x.{ext}")).unwrap();
        assert_eq!(back.len(), refs.len(), "{f}");
        assert_eq!(back[0].name, refs[0].name, "{f}");
    }
    // switch storage to Markdown and convert
    lib.format = crate::formats::StoreFormat::Markdown;
    assert_eq!(lib.convert_all().unwrap(), imported.len());
    let md = Library::open(dir.clone());
    assert_eq!(md.entries.len(), imported.len());
    assert!(md.entries.iter().all(|e| e.path.as_ref().is_some_and(|p| p.extension().is_some_and(|x| x == "md"))));
    // trash and restore keep the recipe
    let uid = imported[0].uid.clone();
    lib.trash(&uid).unwrap();
    assert_eq!(lib.trash_entries().len(), 1);
    lib.restore(&uid).unwrap();
    assert!(lib.get(&uid).is_some());
    assert!(lib.trash_entries().is_empty());
    println!("ok: {:?}", lib.entries.iter().map(|e| e.recipe.name.clone()).collect::<Vec<_>>());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The JSON interface as the egui front end (Linux/Windows) uses it, against a real folder.
/// Only this test touches the global state of `call`.
#[test]
fn json_interface_against_a_folder() {
    use serde_json::{json, Value};
    let call = |v: Value| -> Value {
        let out: Value = serde_json::from_str(&crate::call(&v.to_string())).unwrap();
        assert_eq!(out["ok"], json!(true), "{v} -> {out}");
        out["data"].clone()
    };
    // keep the person's own config untouched
    let base = std::env::temp_dir().join(format!("rezeptbuch-json-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    // XDG_CONFIG_HOME only counts on Linux; REZEPTBUCH_CONFIG_DIR works on Windows and macOS too
    std::env::set_var("REZEPTBUCH_CONFIG_DIR", base.join("config"));
    std::env::set_var("XDG_CONFIG_HOME", base.join("config"));
    let dir = base.join("Kochbuch");

    let steps = call(json!({"cmd": "steps", "text": "Soße:\n1. Rühren\n2. 5 Min. köcheln"}));
    assert_eq!(steps.as_array().unwrap().len(), 3);
    assert_eq!(steps[2]["number"], json!(2));

    let st = call(json!({"cmd": "open", "dir": dir}));
    assert_eq!(st["open"], json!(true));
    let saved = call(json!({"cmd": "update", "fields": {
        "uid": "T-1", "name": "Linsensuppe", "ingredients": "200 g Linsen\n1 Zwiebel", "directions": "Kochen"}}));
    assert_eq!(saved["name"], json!("Linsensuppe"));
    assert_eq!(call(json!({"cmd": "recipes"})).as_array().unwrap().len(), 1);

    // another device adds a recipe -> poll notices it
    let mut other = crate::library::Library::open(dir.clone());
    let mut r = crate::recipe::Recipe::new_empty();
    r.name = "Brot".into();
    std::thread::sleep(std::time::Duration::from_millis(20));
    other.save(r).unwrap();
    assert_eq!(call(json!({"cmd": "poll"})), json!(true));
    assert_eq!(call(json!({"cmd": "recipes"})).as_array().unwrap().len(), 2);
    assert_eq!(call(json!({"cmd": "poll"})), json!(false));

    // shopping list by aisle, pantry items are ticked off
    call(json!({"cmd": "doc_set", "name": "pantry", "value": [{"id": "p1", "name": "Zwiebel", "in_stock": true}]}));
    let lists = call(json!({"cmd": "doc_get", "name": "groceries"}));
    let list_id = lists[0]["id"].as_str().unwrap_or("").to_string();
    assert_eq!(call(json!({"cmd": "grocery_add_recipes", "list_id": list_id, "uids": ["T-1"], "factor": 2.0})), json!(2));
    let items = call(json!({"cmd": "doc_get", "name": "groceries"}))[0]["items"].clone();
    assert_eq!(items[0]["quantity"], json!("400 g"));
    assert_eq!(items[1]["checked"], json!(true));
    // our own write is not reported as a change from elsewhere
    assert_eq!(call(json!({"cmd": "poll"})), json!(false));

    // trash, restore, storage format
    call(json!({"cmd": "trash", "uid": "T-1"}));
    assert_eq!(call(json!({"cmd": "trash_list"})).as_array().unwrap().len(), 1);
    call(json!({"cmd": "restore", "uid": "T-1"}));
    let f = call(json!({"cmd": "set_format", "format": "markdown", "convert": true}));
    assert_eq!(f["status"]["format"], json!("markdown"));
    assert!(dir.join("Linsensuppe.md").exists());
    let _ = std::fs::remove_dir_all(&base);
}
