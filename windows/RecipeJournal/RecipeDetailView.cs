// The recipe page: photo and facts, scaled ingredients to tick off, numbered steps with timer
// buttons, notes. Recipes in the trash show restore / delete instead.
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.System;
using Microsoft.UI.Xaml.Controls.Primitives;

namespace RecipeJournal;

public sealed class RecipeDetailView : UserControl
{
    readonly RecipesPage _page;
    readonly MainWindow _w;
    readonly string _uid;
    readonly double _factor;
    AppModel M => _w.Model;

    public RecipeDetailView(RecipesPage page, MainWindow w, string uid, double factor, Button? back)
    {
        _page = page; _w = w; _uid = uid; _factor = factor;
        var s = M.SummaryOf(uid);
        var r = M.RecipeOf(uid);
        if (s == null || r == null)
        {
            Content = Ui.Empty("", I18n.T("Rezept nicht gefunden"), I18n.T("Es wurde vielleicht auf einem anderen Gerät gelöscht."));
            return;
        }
        bool trashed = M.InTrash(uid);

        var root = new Grid();
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        root.Children.Add(Toolbar(s, r, trashed, back));

        var body = Ui.Col(20);
        body.Padding = new Thickness(28, 12, 28, 28);
        body.MaxWidth = 1000;
        body.HorizontalAlignment = HorizontalAlignment.Left;
        body.Children.Add(Header(s, r, trashed));
        if (!trashed || true)
        {
            body.Children.Add(Section(I18n.T("Zutaten"), Ingredients(r)));
            body.Children.Add(Section(I18n.T("Zubereitung"), Steps(r)));
        }
        if (!string.IsNullOrWhiteSpace(r.Notes)) body.Children.Add(Section(I18n.T("Notizen"), Ui.Text(r.Notes)));
        if (!string.IsNullOrWhiteSpace(r.NutritionalInfo)) body.Children.Add(Section(I18n.T("Nährwerte"), Ui.Text(r.NutritionalInfo)));
        if (!string.IsNullOrWhiteSpace(r.Created) && r.Created.Length >= 10) body.Children.Add(Ui.Caption(I18n.Tf("Angelegt am %@", r.Created[..10])));

        var scroll = new ScrollViewer { Content = body, VerticalScrollBarVisibility = ScrollBarVisibility.Auto };
        Grid.SetRow(scroll, 1);
        root.Children.Add(scroll);
        Content = root;
    }

    UIElement Toolbar(Summary s, Recipe r, bool trashed, Button? back)
    {
        var bar = new CommandBar { DefaultLabelPosition = CommandBarDefaultLabelPosition.Right, IsOpen = false, Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent), HorizontalAlignment = HorizontalAlignment.Right };
        AppBarButton Btn(string label, string glyph, Action click, VirtualKey? key = null, VirtualKeyModifiers mod = VirtualKeyModifiers.None)
        {
            var b = new AppBarButton { Label = label, Icon = Ui.Icon(glyph) };
            b.Click += (_, _) => click();
            ToolTipService.SetToolTip(b, key == null ? label : $"{label} ({(mod == VirtualKeyModifiers.Control ? "Ctrl+" : "")}{key})");
            return b;
        }
        if (trashed)
        {
            bar.PrimaryCommands.Add(Btn(I18n.T("Wiederherstellen"), "", () => M.Restore(_uid)));
            bar.PrimaryCommands.Add(Btn(I18n.T("Endgültig löschen"), "", _page.DeleteSelected));
        }
        else
        {
            bar.PrimaryCommands.Add(Btn(I18n.T("Kochen"), "\uE768", _page.CookSelected));
            bar.PrimaryCommands.Add(Btn(I18n.T("Zur Einkaufsliste"), "", () => M.AddToGroceries(new[] { _uid }, _factor)));
            bar.PrimaryCommands.Add(Btn(M.Settings.Pinned.Contains(_uid) ? I18n.T("Lösen") : I18n.T("Anheften"), M.Settings.Pinned.Contains(_uid) ? "" : "", () => M.TogglePin(_uid)));
            var share = new AppBarButton { Label = I18n.T("Teilen"), Icon = Ui.Icon("") };
            var menu = new MenuFlyout();
            foreach (var f in Formats.Export)
            {
                var fmt = f;
                menu.Items.Add(Ui.Item(fmt.Title + " …", () => _ = ExportAsync(s.Name, fmt.Id)));
            }
            share.Flyout = menu;
            bar.PrimaryCommands.Add(share);
            bar.PrimaryCommands.Add(Btn(I18n.T("Bearbeiten"), "", _page.EditSelected, VirtualKey.E, VirtualKeyModifiers.Control));
            bar.PrimaryCommands.Add(Btn(I18n.T("Löschen"), "", _page.DeleteSelected, VirtualKey.Delete));
        }
        var g = new Grid { Padding = new Thickness(8, 4, 8, 0) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.ColumnDefinitions.Add(new ColumnDefinition());
        if (back != null) g.Children.Add(back);
        Grid.SetColumn(bar, 1);
        g.Children.Add(bar);
        return g;
    }

    async Task ExportAsync(string name, string format)
    {
        var ext = M.ExportExt(format, 1);
        var path = await Pickers.SaveFileAsync(_w, name.Replace('/', '-'), ext, Formats.Export.First(f => f.Id == format).Title);
        if (path != null) M.Export(new[] { _uid }, path, format);
    }

    UIElement Header(Summary s, Recipe r, bool trashed)
    {
        var grid = new Grid { ColumnSpacing = 24 };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition());

        UIElement photo = Ui.Letter(r.Name, 150, 14);
        if (s.HasPhoto)
        {
            var img = new Image { Stretch = Stretch.UniformToFill };
            var frame = new Border { Width = 260, Height = 195, CornerRadius = new CornerRadius(12), Child = img, Background = Ui.Res("ControlFillColorSecondaryBrush") };
            photo = frame;
            _ = LoadPhoto(img, s);
        }
        grid.Children.Add(photo);

        var info = Ui.Col(10);
        info.Children.Add(Ui.Title(r.Name));

        var rating = new RatingControl { Value = r.Rating > 0 ? r.Rating : -1, IsClearEnabled = true, IsReadOnly = trashed };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(rating, I18n.T("Bewertung"));
        rating.ValueChanged += (_, _) =>
        {
            var v = rating.Value < 0 ? 0 : (int)rating.Value;
            if (v != r.Rating) M.Update(_uid, new() { ["rating"] = v });
        };
        var fav = new ToggleButton { IsChecked = r.OnFavorites, IsEnabled = !trashed, Content = Ui.Row(6, Ui.Icon(r.OnFavorites ? "" : "", 14), new TextBlock { Text = I18n.T("Favorit") }) };
        fav.Click += (_, _) => M.Update(_uid, new() { ["on_favorites"] = fav.IsChecked == true });
        info.Children.Add(Ui.Row(12, rating, fav));

        if (r.Categories.Count > 0)
        {
            var chips = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
            foreach (var c in r.Categories) chips.Children.Add(Ui.Pill(c));
            info.Children.Add(chips);
        }

        // facts
        var facts = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        void Fact(string label, string value) { if (!string.IsNullOrWhiteSpace(value)) facts.Children.Add(Ui.Card(Ui.Col(0, Ui.Caption(label), Ui.Text(value, "BodyStrongTextBlockStyle")), 10)); }
        Fact(I18n.T("Portionen"), _factor == 1 ? r.Servings : M.Scaled(r.Servings, _factor));
        Fact(I18n.T("Vorbereitung"), r.PrepTime);
        Fact(I18n.T("Kochzeit"), r.CookTime);
        Fact(I18n.T("Gesamtzeit"), r.TotalTime);
        Fact(I18n.T("Schwierigkeit"), r.Difficulty);
        

        if (!string.IsNullOrWhiteSpace(r.Source) || !string.IsNullOrWhiteSpace(r.SourceUrl))
        {
            var src = Ui.Row(8, Ui.Caption(I18n.T("Quelle")));
            if (Uri.TryCreate(r.SourceUrl, UriKind.Absolute, out var uri) && (uri.Scheme == "http" || uri.Scheme == "https"))
                src.Children.Add(new HyperlinkButton { Content = string.IsNullOrWhiteSpace(r.Source) ? uri.Host : r.Source, NavigateUri = uri, Padding = new Thickness(0) });
            else src.Children.Add(Ui.Text(r.Source));
            info.Children.Add(src);
        }
        Grid.SetColumn(info, 1);
        grid.Children.Add(info);
        if (facts.Children.Count == 0) return grid;
        // facts below photo and title, so they never get cut off
        var wrap = new VariableSizedWrapGrid { Orientation = Orientation.Horizontal, ItemWidth = 132, ItemHeight = 64 };
        foreach (var f in facts.Children.ToList()) { facts.Children.Remove(f); if (f is FrameworkElement fe) fe.Margin = new Thickness(0, 0, 8, 8); wrap.Children.Add(f); }
        return Ui.Col(16, grid, wrap);
    }

    async Task LoadPhoto(Image img, Summary s) => img.Source = await M.PhotoAsync(s, 520);

    UIElement Section(string title, UIElement content) => Ui.Col(10, Ui.Subtitle(title), content);

    UIElement Ingredients(Recipe r)
    {
        var col = Ui.Col(4);
        // scale control
        var scale = new DropDownButton { Content = I18n.T("Portionen") + ": " + Formats.FactorLabel(_factor), HorizontalAlignment = HorizontalAlignment.Left };
        var menu = new MenuFlyout();
        foreach (var f in Formats.Factors)
        {
            var factor = f;
            var item = new RadioMenuFlyoutItem { Text = Formats.FactorLabel(f), GroupName = "factor", IsChecked = f == _factor };
            item.Click += (_, _) => _page.SetFactor(factor);
            menu.Items.Add(item);
        }
        scale.Flyout = menu;
        col.Children.Add(scale);

        var text = M.Scaled(r.Ingredients, _factor);
        var lines = text.Replace("\r", "").Split('\n');
        if (lines.All(string.IsNullOrWhiteSpace)) { col.Children.Add(Ui.Text(I18n.T("Keine Zutaten eingetragen"), secondary: true)); return col; }
        foreach (var raw in lines)
        {
            var line = raw.Trim();
            if (line.Length == 0) { col.Children.Add(new Border { Height = 6 }); continue; }
            if (line.EndsWith(':') && line.Length < 48)
            {
                col.Children.Add(new TextBlock { Text = line.TrimEnd(':'), Style = Ui.Sty("BodyStrongTextBlockStyle"), Foreground = Ui.Res("AccentTextFillColorPrimaryBrush"), Margin = new Thickness(0, 8, 0, 0) });
                continue;
            }
            var (qty, rest) = M.Quantity(line);
            var tb = new TextBlock { TextWrapping = TextWrapping.Wrap };
            if (qty.Length > 0) tb.Inlines.Add(new Microsoft.UI.Xaml.Documents.Run { Text = qty + " ", FontWeight = FontWeights.SemiBold, Foreground = Ui.Res("AccentTextFillColorPrimaryBrush") });
            tb.Inlines.Add(new Microsoft.UI.Xaml.Documents.Run { Text = rest });
            var cb = new CheckBox { Content = tb, MinWidth = 0 };
            cb.Checked += (_, _) => { tb.TextDecorations = Windows.UI.Text.TextDecorations.Strikethrough; tb.Opacity = 0.55; };
            cb.Unchecked += (_, _) => { tb.TextDecorations = Windows.UI.Text.TextDecorations.None; tb.Opacity = 1; };
            col.Children.Add(cb);
        }
        return col;
    }

    UIElement Steps(Recipe r)
    {
        var col = Ui.Col(14);
        var steps = M.Steps(r.Directions);
        if (steps.Count == 0) { col.Children.Add(Ui.Text(I18n.T("Keine Zubereitung eingetragen"), secondary: true)); return col; }
        foreach (var step in steps)
        {
            if (step.Heading)
            {
                col.Children.Add(new TextBlock { Text = step.Text.TrimEnd(':'), Style = Ui.Sty("BodyStrongTextBlockStyle"), Foreground = Ui.Res("AccentTextFillColorPrimaryBrush"), Margin = new Thickness(0, 8, 0, 0) });
                continue;
            }
            var badge = new Border
            {
                Width = 28, Height = 28, CornerRadius = new CornerRadius(14), VerticalAlignment = VerticalAlignment.Top,
                Background = Ui.Res("AccentFillColorDefaultBrush"),
                Child = new TextBlock { Text = step.Number.ToString(), Foreground = Ui.Res("TextOnAccentFillColorPrimaryBrush"), HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center, FontWeight = FontWeights.SemiBold },
            };
            var text = Ui.Col(6, Ui.Text(step.Text));
            var hints = M.TimerHints(step.Text);
            if (hints.Count > 0)
            {
                var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
                foreach (var h in hints)
                {
                    var hint = h;
                    var b = Ui.Button(hint.Label, () => { M.StartTimer(hint.Label, hint.Seconds); _page.RefreshTimers(); }, "", tip: I18n.T("Timer starten"));
                    row.Children.Add(b);
                }
                text.Children.Add(row);
            }
            var g = new Grid { ColumnSpacing = 14 };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            g.ColumnDefinitions.Add(new ColumnDefinition());
            g.Children.Add(badge);
            Grid.SetColumn(text, 1);
            g.Children.Add(text);
            col.Children.Add(g);
        }
        return col;
    }
}
