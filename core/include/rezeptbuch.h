/*
 * Rezeptbuch core – C interface shared by every native front end.
 *
 *   macOS   SwiftUI     links librezeptbuch_core.a
 *   Windows WinUI 3/C#  P/Invoke rezeptbuch_core.dll
 *   Linux   egui        uses the Rust crate directly (rezeptbuch_core::call)
 *
 * One call in, one JSON answer out:
 *   request  {"cmd": "recipes"}
 *   answer   {"ok": true, "data": [...]}   or   {"ok": false, "error": "..."}
 *
 * Commands: status, open_demo, open_saved, open{dir,copy}, forget_cookbook{dir},
 *   recipes, recipe{uid}, photo{uid}, update{fields}, save{recipe}, trash{uid},
 *   restore{uid}, purge{uid?}, trash_list, search{query}, categories,
 *   import{paths}, export{uids,path}, poll, rescan, doc_get{name}, doc_set{name,value}
 *   (name = groceries | pantry | meals | menus | settings),
 *   grocery_add_recipes{list_id,uids,factor}, parse_web{scripts,url,html},
 *   timers{text}, steps{text} (numbered cooking steps), scale_text{text,factor}, split_quantity{line}, aisle{name}, aisles,
 *   parse_text{text} (scan/OCR/clipboard -> recipe draft), list_items{text},
 *   set_format{format,convert}, export_ext{format,count}.
 * The core is thread-safe; calls may come from any thread.
 */
#ifndef REZEPTBUCH_H
#define REZEPTBUCH_H

#ifdef __cplusplus
extern "C" {
#endif

/* Handle one JSON request (UTF-8). Free the answer with rb_free. */
char *rb_call(const char *request_json);

/* Release a string returned by rb_call. */
void rb_free(char *answer);

#ifdef __cplusplus
}
#endif

#endif
