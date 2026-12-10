// Formats for sharing / exporting and for storing a cookbook (open ones first).
namespace RecipeJournal;

public static class Formats
{
    public static List<FormatOption> Export => new()
    {
        new("json", I18n.T("schema.org JSON"), I18n.T("Offener Web-Standard – lesen Nextcloud Kochbuch, Mealie, Tandoor, KitchenOwl u. v. m.")),
        new("nextcloud", I18n.T("Nextcloud Kochbuch (ZIP)"), I18n.T("Ordner je Rezept mit recipe.json und Foto")),
        new("markdown", I18n.T("Markdown"), I18n.T("Lesbar in jedem Editor, Obsidian oder Git")),
        new("cooklang", I18n.T("Cooklang"), I18n.T("Offene Rezept-Auszeichnungssprache (.cook)")),
        new("paprika", I18n.T("Paprika (.paprikarecipes)"), I18n.T("App-spezifisch, für Paprika-kompatible Apps")),
    };

    public static List<FormatOption> Storage => new()
    {
        new("schema", I18n.T("schema.org JSON (empfohlen)"), I18n.T("Ein Ordner je Rezept mit recipe.json und full.jpg – dasselbe Format wie Nextcloud Kochbuch; Mealie, Tandoor und viele andere lesen es.")),
        new("markdown", I18n.T("Markdown"), I18n.T("Eine .md-Datei je Rezept plus Foto – ideal für Obsidian, Git oder jeden Texteditor.")),
        new("paprika", I18n.T("Paprika (.paprikarecipe)"), I18n.T("App-spezifisches, nicht offen dokumentiertes Format – nur für Kompatibilität.")),
    };

    public static string[] MealSlots => new[] { I18n.T("Frühstück"), I18n.T("Mittagessen"), I18n.T("Abendessen"), I18n.T("Snack") };
    public static readonly double[] Factors = { 0.5, 1, 1.5, 2, 3, 4 };

    public static string FactorLabel(double f) => f switch { 0.5 => "½×", 1.5 => "1½×", _ => $"{(long)f}×" };
}
