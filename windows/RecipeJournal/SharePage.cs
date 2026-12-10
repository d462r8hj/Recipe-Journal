// Import (files, folder, web page, text) and export of the whole cookbook.
using System.Net.Http;
using System.Text.RegularExpressions;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace RecipeJournal;

public sealed class SharePage : UserControl, IPage
{
    readonly MainWindow _w;
    AppModel M => _w.Model;
    static readonly HttpClient Http = CreateHttp();

    static HttpClient CreateHttp()
    {
        var h = new HttpClient { Timeout = TimeSpan.FromSeconds(20) };
        h.DefaultRequestHeaders.UserAgent.ParseAdd("Mozilla/5.0 (Windows NT 10.0; Win64; x64) RecipeJournal/0.5");
        h.DefaultRequestHeaders.AcceptLanguage.ParseAdd("de,en;q=0.8");
        return h;
    }

    public SharePage(MainWindow w)
    {
        _w = w;
        var col = Ui.Col(12);
        col.Padding = new Thickness(28, 16, 28, 28);
        col.MaxWidth = 900;
        col.HorizontalAlignment = HorizontalAlignment.Left;
        col.Children.Add(Ui.Title(I18n.T("Teilen & Import")));

        col.Children.Add(Ui.Subtitle(I18n.T("Importieren")));
        col.Children.Add(Row("", I18n.T("Dateien importieren …"), I18n.T("schema.org JSON, Nextcloud-ZIP, Markdown, Cooklang, HTML, Paprika – oder ziehe Dateien einfach ins Fenster."), I18n.T("Dateien wählen"), () => _ = _w.ImportFilesAsync(), "Ctrl+I"));
        col.Children.Add(Row("", I18n.T("Ordner importieren …"), I18n.T("Alle Rezepte eines Ordners, z. B. aus Nextcloud Kochbuch oder einer anderen App."), I18n.T("Ordner wählen"), () => _ = _w.ImportFolderAsync()));
        col.Children.Add(Row("", I18n.T("Von einer Webseite"), I18n.T("Fast alle Rezeptseiten enthalten das Rezept als schema.org-Daten."), I18n.T("Adresse eingeben"), () => _ = WebAsync()));
        col.Children.Add(Row("", I18n.T("Aus Text"), I18n.T("Kopierten Text einfügen – Name, Zutaten und Zubereitung werden erkannt."), I18n.T("Text einfügen"), () => _ = TextAsync()));

        col.Children.Add(new Border { Height = 8 });
        col.Children.Add(Ui.Subtitle(I18n.T("Exportieren")));
        col.Children.Add(Ui.Caption(I18n.T("Exportiert alle Rezepte (ohne Papierkorb). Einzelne Rezepte teilst du über „Teilen“ auf der Rezeptseite.")));
        foreach (var f in Formats.Export)
        {
            var fmt = f;
            col.Children.Add(Row("", fmt.Title, fmt.Detail, I18n.T("Exportieren …"), () => _ = ExportAllAsync(fmt)));
        }
        Content = new ScrollViewer { Content = col };
    }

    UIElement Row(string glyph, string title, string detail, string action, Action onClick, string? key = null)
    {
        var g = new Grid { ColumnSpacing = 16 };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.ColumnDefinitions.Add(new ColumnDefinition());
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var icon = Ui.Icon(glyph, 20);
        icon.VerticalAlignment = VerticalAlignment.Center;
        g.Children.Add(icon);
        var text = Ui.Col(2, Ui.Text(title, "BodyStrongTextBlockStyle"), Ui.Caption(detail));
        Grid.SetColumn(text, 1);
        g.Children.Add(text);
        var b = Ui.Button(action, onClick, tip: key);
        b.VerticalAlignment = VerticalAlignment.Center;
        Grid.SetColumn(b, 2);
        g.Children.Add(b);
        return Ui.Card(g, 14);
    }

    public void Refresh() { }

    async Task WebAsync()
    {
        string? url = null;
        try
        {
            var clip = Windows.ApplicationModel.DataTransfer.Clipboard.GetContent();
            if (clip.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.Text))
            {
                var t = (await clip.GetTextAsync()).Trim();
                if (t.StartsWith("http://") || t.StartsWith("https://")) url = t;
            }
        }
        catch { }
        url = await Ui.Prompt(_w.XamlRootOf, I18n.T("Von einer Webseite"), "https://…", I18n.T("Importieren"), url ?? "");
        if (string.IsNullOrWhiteSpace(url)) return;
        url = url.Trim();
        if (!url.Contains("://")) url = "https://" + url;
        _w.SetBusy(I18n.T("Lade Webseite …"));
        try
        {
            var html = await Http.GetStringAsync(url);
            var scripts = Regex.Matches(html, @"<script[^>]*type\s*=\s*[""']application/ld\+json[""'][^>]*>(.*?)</script>", RegexOptions.Singleline | RegexOptions.IgnoreCase)
                .Select(m => System.Net.WebUtility.HtmlDecode(m.Groups[1].Value)).ToList();
            var found = Core.List<Recipe>(new { cmd = "parse_web", scripts, url, html });
            if (found.Count == 0) { M.Say(I18n.T("Auf dieser Seite wurde kein Rezept gefunden")); return; }
            var r = found[0];
            r.Uid = Guid.NewGuid().ToString().ToUpperInvariant();
            if (string.IsNullOrEmpty(r.Created)) r.Created = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss");
            if (Uri.TryCreate(r.ImageUrl, UriKind.Absolute, out var img))
            {
                try
                {
                    var tmp = Path.Combine(Path.GetTempPath(), "recipe-journal-" + Guid.NewGuid() + ".img");
                    await File.WriteAllBytesAsync(tmp, await Http.GetByteArrayAsync(img));
                    r.PhotoData = await ImageUtil.ToJpegBase64Async(tmp, 1600);
                    r.Photo = Guid.NewGuid() + ".jpg";
                    File.Delete(tmp);
                }
                catch { }
            }
            _w.ShowOverlay(new EditorView(_w, r, true));
        }
        catch (Exception e) { M.Say(I18n.T("Webseite konnte nicht geladen werden") + ": " + e.Message); }
        finally { _w.SetBusy(null); }
    }

    async Task TextAsync()
    {
        var text = await Ui.Prompt(_w.XamlRootOf, I18n.T("Aus Text"), I18n.T("Rezepttext"), I18n.T("Weiter"), multiline: true,
            message: I18n.T("Die erste Zeile wird zum Namen; Zutaten und Zubereitung werden erkannt. Du kannst alles danach anpassen."));
        if (string.IsNullOrWhiteSpace(text)) return;
        try
        {
            var r = Core.Get<Recipe>(new { cmd = "parse_text", text });
            r.Uid = Guid.NewGuid().ToString().ToUpperInvariant();
            r.Created = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss");
            _w.ShowOverlay(new EditorView(_w, r, true));
        }
        catch (Exception e) { M.SayError(e); }
    }

    async Task ExportAllAsync(FormatOption fmt)
    {
        var uids = M.Recipes.Select(r => r.Uid).ToList();
        if (uids.Count == 0) { M.Say(I18n.T("Keine Rezepte")); return; }
        var ext = M.ExportExt(fmt.Id, uids.Count);
        var path = await Pickers.SaveFileAsync(_w, M.CookbookName, ext, fmt.Title);
        if (path == null) return;
        _w.SetBusy(I18n.T("Exportiere …"));
        await Task.Run(() => M.Export(uids, path, fmt.Id));
        _w.SetBusy(null);
    }
}
