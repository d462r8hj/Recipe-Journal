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
