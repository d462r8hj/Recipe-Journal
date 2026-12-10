// First start: choose where the cookbook lives, or look around with sample recipes.
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Imaging;

namespace RecipeJournal;

public sealed class OnboardingView : UserControl, IOverlay
{
    readonly MainWindow _w;

    public OnboardingView(MainWindow w)
    {
        _w = w;
        var col = Ui.Col(16);
        col.MaxWidth = 620;
        col.HorizontalAlignment = HorizontalAlignment.Center;
        col.VerticalAlignment = VerticalAlignment.Center;
        col.Padding = new Thickness(24);

        col.Children.Add(new Image { Source = new BitmapImage(new Uri(Path.Combine(AppContext.BaseDirectory, "Assets", "logo.png"))), Width = 96, Height = 96, HorizontalAlignment = HorizontalAlignment.Left });
        col.Children.Add(Ui.Text(I18n.T("Willkommen bei Recipe-Journal"), "TitleLargeTextBlockStyle"));
        col.Children.Add(Ui.Text(I18n.T("Wo sollen deine Rezepte liegen? Jedes Rezept wird offen als schema.org-JSON gespeichert (kompatibel mit Nextcloud Kochbuch, Mealie, Tandoor). Wähle einen Ordner in Nextcloud, Syncthing, Dropbox oder auf einem Netzlaufwerk, damit es auf all deinen Geräten verfügbar ist.")));

        var actions = Ui.Col(8);
        actions.Children.Add(Choice("", I18n.T("Ordner wählen …"), I18n.T("Funktioniert mit jedem Ordner: Nextcloud, Syncthing, Dropbox, OneDrive, Netzlaufwerk oder Git. Einkaufslisten, Vorräte, Speiseplan und Menüs liegen als JSON im Unterordner „Rezeptbuch-Daten“. Änderungen von anderen Geräten werden automatisch geladen."), () => _ = _w.ChooseCookbookAsync(false), accent: true));
        var oneDrive = Environment.GetEnvironmentVariable("OneDrive");
        if (!string.IsNullOrEmpty(oneDrive) && Directory.Exists(oneDrive))
        {
            var target = Path.Combine(oneDrive, "Rezepte");
            actions.Children.Add(Choice("", I18n.T("OneDrive verwenden"), target, () =>
            {
                Directory.CreateDirectory(target);
                _w.Model.OpenCookbook(target);
                if (_w.Model.Status.Open) _w.HideOverlay();
            }));
        }
        foreach (var c in _w.Model.Status.Cookbooks)
        {
            var path = c.Path;
            actions.Children.Add(Choice("", c.Name, $"{c.Service} · {c.Path}", () => { _w.Model.OpenCookbook(path); if (_w.Model.Status.Open) _w.HideOverlay(); }));
        }
        actions.Children.Add(Choice("", I18n.T("Beispielrezepte ansehen"), I18n.T("Beispielrezepte (nicht gespeichert)"), () => { _w.Model.TryWithSamples(); _w.HideOverlay(); }));
        col.Children.Add(actions);

        Content = new ScrollViewer { Content = col };
    }

    UIElement Choice(string glyph, string title, string detail, Action onClick, bool accent = false)
    {
        var g = new Grid { ColumnSpacing = 16, Padding = new Thickness(4) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.ColumnDefinitions.Add(new ColumnDefinition());
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var icon = Ui.Icon(glyph, 22);
        icon.VerticalAlignment = VerticalAlignment.Center;
        g.Children.Add(icon);
        var text = Ui.Col(2, Ui.Text(title, "BodyStrongTextBlockStyle"), Ui.Caption(detail));
        Grid.SetColumn(text, 1);
        g.Children.Add(text);
        var chevron = Ui.Icon("", 12);
        chevron.VerticalAlignment = VerticalAlignment.Center;
        Grid.SetColumn(chevron, 2);
        g.Children.Add(chevron);
        var b = new Button { Content = g, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch, Padding = new Thickness(12) };
        if (accent) b.Style = Ui.Sty("AccentButtonStyle");
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(b, title);
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetHelpText(b, detail);
        b.Click += (_, _) => onClick();
        return b;
    }

    // Without an open cookbook there is nothing behind this page.
    public void OnEscape() { }
}
