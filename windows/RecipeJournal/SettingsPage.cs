// Settings in the style of Windows 11 settings: cookbook, storage format, appearance, language, trash, about.
using System.Diagnostics;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace RecipeJournal;

public sealed class SettingsPage : UserControl, IPage
{
    readonly MainWindow _w;
    AppModel M => _w.Model;

    public SettingsPage(MainWindow w) { _w = w; }

    public void Refresh()
    {
        var col = Ui.Col(6);
        col.Padding = new Thickness(28, 16, 28, 28);
        col.MaxWidth = 900;
        col.HorizontalAlignment = HorizontalAlignment.Left;
        col.Children.Add(Ui.Title(I18n.T("Einstellungen")));

        // cookbook
        col.Children.Add(Group(I18n.T("Kochbuch")));
        var where = M.Status.Demo == true ? I18n.T("Beispielrezepte (nicht gespeichert)") : M.Status.Dir ?? "";
        var service = M.Status.Demo == true || string.IsNullOrEmpty(M.Status.Service) ? "" : M.Status.Service + " · ";
        col.Children.Add(Setting("", M.CookbookName, service + where + " · " + I18n.Tf("%lld Rezepte", M.Recipes.Count),
            Ui.Row(8,
                M.Status.Demo == true ? new Border() : Ui.Button(I18n.T("Im Explorer zeigen"), () => { if (Directory.Exists(M.Status.Dir)) Process.Start(new ProcessStartInfo("explorer.exe", $"\"{M.Status.Dir}\"") { UseShellExecute = true }); }),
                Ui.Button(I18n.T("Ordner wählen …"), () => _ = _w.ChooseCookbookAsync(false), tip: "Ctrl+O"))));
        if (M.Status.Demo == true)
            col.Children.Add(Setting("", I18n.T("Beispielrezepte übernehmen"), I18n.T("Kopiert die Beispielrezepte in einen Ordner deiner Wahl."),
                Ui.Button(I18n.T("Ordner wählen …"), () => _ = _w.ChooseCookbookAsync(true))));
        foreach (var c in M.Status.Cookbooks.Where(c => c.Path != M.Status.Dir))
        {
            var path = c.Path;
            col.Children.Add(Setting("", c.Name, $"{c.Service} · {c.Path}",
                Ui.Row(8, Ui.Button(I18n.T("Öffnen"), () => { M.OpenCookbook(path); Refresh(); }),
                          Ui.Button(I18n.T("Vergessen"), () => { M.ForgetCookbook(path); Refresh(); }))));
        }
        if (M.Status.Errors is { Count: > 0 } errors)
            col.Children.Add(new InfoBar { IsOpen = true, IsClosable = false, Severity = InfoBarSeverity.Warning, Title = I18n.Tf("%lld Dateien konnten nicht gelesen werden", errors.Count), Message = string.Join("\n", errors.Take(5)) });

        // storage format
        col.Children.Add(Group(I18n.T("Speicherformat")));
        var formats = new RadioButtons();
        var current = M.Settings.StorageFormat;
        foreach (var f in Formats.Storage)
            formats.Items.Add(new RadioButton { Content = Ui.Col(0, Ui.Text(f.Title, "BodyStrongTextBlockStyle"), Ui.Caption(f.Detail)), Tag = f.Id, IsChecked = f.Id == current });
        formats.SelectionChanged += async (_, _) =>
        {
            if (formats.SelectedItem is not RadioButton rb || rb.Tag is not string id || id == M.Settings.StorageFormat) return;
            var res = await new ContentDialog
            {
                XamlRoot = _w.XamlRootOf, Title = I18n.T("Speicherformat ändern"),
                Content = new TextBlock { Text = I18n.T("Sollen die vorhandenen Rezepte in das neue Format umgewandelt werden? Sonst werden nur neue und geänderte Rezepte im neuen Format gespeichert."), TextWrapping = TextWrapping.Wrap },
                PrimaryButtonText = I18n.T("Alle umwandeln"), SecondaryButtonText = I18n.T("Nur neue"), CloseButtonText = I18n.T("Abbrechen"), DefaultButton = ContentDialogButton.Primary,
            }.ShowAsync();
            if (res == ContentDialogResult.None) { Refresh(); return; }
            _w.SetBusy(I18n.T("Wandle um …"));
            await M.SetStorageFormatAsync(id, res == ContentDialogResult.Primary);
            _w.SetBusy(null);
            Refresh();
        };
        col.Children.Add(Ui.Card(formats));
        if (M.Status.ForeignCount is > 0)
            col.Children.Add(Ui.Caption(I18n.Tf("%lld Rezepte liegen in einem anderen Format vor.", M.Status.ForeignCount!.Value)));

        // appearance
        col.Children.Add(Group(I18n.T("Darstellung")));
        var theme = new ComboBox { MinWidth = 200 };
        foreach (var (id, label) in new[] { ("System", I18n.T("Wie im System")), ("Light", I18n.T("Hell")), ("Dark", I18n.T("Dunkel")) })
            theme.Items.Add(new ComboBoxItem { Content = label, Tag = id, IsSelected = M.Prefs.Theme == id });
        theme.SelectionChanged += (_, _) => { if ((theme.SelectedItem as ComboBoxItem)?.Tag is string id) _w.SetTheme(id); };
        col.Children.Add(Setting("", I18n.T("Farbschema"), I18n.T("Hell, dunkel oder wie im System"), theme));

        var lang = new ComboBox { MinWidth = 200 };
        foreach (var (id, label) in new[] { ("", I18n.T("Wie im System")), ("de", "Deutsch"), ("en", "English") })
            lang.Items.Add(new ComboBoxItem { Content = label, Tag = id, IsSelected = (M.Prefs.Lang ?? "") == id });
        lang.SelectionChanged += (_, _) =>
        {
            if ((lang.SelectedItem as ComboBoxItem)?.Tag is not string id) return;
            M.Prefs.Lang = id.Length == 0 ? null : id;
            M.Prefs.Save();
            M.Say(I18n.T("Die Sprache ändert sich beim nächsten Start"));
        };
        col.Children.Add(Setting("", I18n.T("Sprache"), I18n.T("Die Sprache ändert sich beim nächsten Start"), lang));

        // trash
        col.Children.Add(Group(I18n.T("Papierkorb")));
        var purge = Ui.Button(I18n.T("Papierkorb leeren"), async () =>
        {
            if (M.Trash.Count == 0) return;
            if (await Ui.Ask(_w.XamlRootOf, I18n.T("Papierkorb leeren?"), I18n.Tf("%lld Rezepte werden endgültig gelöscht.", M.Trash.Count), I18n.T("Endgültig löschen")) == ContentDialogResult.Primary)
            { M.Purge(null); Refresh(); }
        }, "");
        purge.IsEnabled = M.Trash.Count > 0;
        col.Children.Add(Setting("", I18n.T("Papierkorb"), I18n.Tf("%lld Rezepte", M.Trash.Count), purge));

        // about
        col.Children.Add(Group(I18n.T("Info")));
        var version = typeof(App).Assembly.GetName().Version?.ToString(3) ?? "";
        col.Children.Add(Setting("", "Recipe-Journal " + version, I18n.T("Offene Rezeptverwaltung – deine Rezepte bleiben in deinem Ordner. MIT-Lizenz."),
            new HyperlinkButton { Content = "GitHub", NavigateUri = new Uri("https://github.com/d462r8hj/Recipe-Journal") }));

        Content = new ScrollViewer { Content = col };
    }

    static TextBlock Group(string title) => new() { Text = title, Style = Ui.Sty("BodyStrongTextBlockStyle"), Margin = new Thickness(0, 18, 0, 4) };

    /// A settings row like in Windows 11: icon, title, description, control on the right.
    static UIElement Setting(string glyph, string title, string detail, FrameworkElement control)
    {
        var g = new Grid { ColumnSpacing = 16, MinHeight = 48 };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.ColumnDefinitions.Add(new ColumnDefinition());
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var icon = Ui.Icon(glyph, 18);
        icon.VerticalAlignment = VerticalAlignment.Center;
        g.Children.Add(icon);
        var text = Ui.Col(0, Ui.Text(title), Ui.Caption(detail));
        text.VerticalAlignment = VerticalAlignment.Center;
        Grid.SetColumn(text, 1);
        g.Children.Add(text);
        control.VerticalAlignment = VerticalAlignment.Center;
        Grid.SetColumn(control, 2);
        g.Children.Add(control);
        return Ui.Card(g, 14);
    }
}
