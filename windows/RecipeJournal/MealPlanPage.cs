// Meal planner: one week, four meals a day.
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System.Globalization;

namespace RecipeJournal;

public sealed class MealPlanPage : UserControl, IPage
{
    readonly MainWindow _w;
    AppModel M => _w.Model;
    DateTime _monday = Monday(DateTime.Today);
    readonly TextBlock _range = Ui.Text("", "SubtitleTextBlockStyle", wrap: false);
    readonly ContentControl _body = new() { HorizontalContentAlignment = HorizontalAlignment.Stretch, VerticalContentAlignment = VerticalAlignment.Stretch };

    static DateTime Monday(DateTime d) => d.AddDays(-(((int)d.DayOfWeek + 6) % 7)).Date;

    public MealPlanPage(MainWindow w)
    {
        _w = w;
        var header = new Grid { ColumnSpacing = 8 };
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.ColumnDefinitions.Add(new ColumnDefinition());
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.Children.Add(Ui.Title(I18n.T("Speiseplaner")));
        _range.VerticalAlignment = VerticalAlignment.Center;
        _range.Margin = new Thickness(16, 0, 0, 0);
        Grid.SetColumn(_range, 1);
        header.Children.Add(_range);
        var nav = Ui.Row(4,
            Ui.IconButton("", I18n.T("Vorige Woche"), () => { _monday = _monday.AddDays(-7); Refresh(); }),
            Ui.Button(I18n.T("Heute"), () => { _monday = Monday(DateTime.Today); Refresh(); }),
            Ui.IconButton("", I18n.T("Nächste Woche"), () => { _monday = _monday.AddDays(7); Refresh(); }),
            Ui.Button(I18n.T("Woche auf die Einkaufsliste"), WeekToGroceries, ""));
        Grid.SetColumn(nav, 2);
        header.Children.Add(nav);

        var root = new Grid { Padding = new Thickness(28, 16, 28, 0), RowSpacing = 14 };
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition());
        root.Children.Add(header);
        Grid.SetRow(_body, 1);
        root.Children.Add(_body);
        Content = root;
    }

    public void Refresh()
    {
        var culture = CultureInfo.CurrentCulture;
        _range.Text = $"{_monday.ToString("d. MMM", culture)} – {_monday.AddDays(6).ToString("d. MMM yyyy", culture)}";
        var col = Ui.Col(10);
        col.Padding = new Thickness(0, 0, 0, 24);
        var slots = Formats.MealSlots;
        for (int d = 0; d < 7; d++)
        {
            var day = _monday.AddDays(d);
            var key = day.ToString("yyyy-MM-dd");
            var g = new Grid { ColumnSpacing = 16 };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(130) });
            g.ColumnDefinitions.Add(new ColumnDefinition());
            var dayLabel = Ui.Col(0, Ui.Text(day.ToString("dddd", culture), "BodyStrongTextBlockStyle"), Ui.Caption(day.ToString("d. MMMM", culture)));
            if (day == DateTime.Today) ((TextBlock)dayLabel.Children[0]).Foreground = Ui.Res("AccentTextFillColorPrimaryBrush");
            g.Children.Add(dayLabel);
            var meals = new StackPanel { Spacing = 6 };
            for (int s = 0; s < slots.Length; s++)
            {
                var slot = s;
                var entries = M.Meals.Where(m => m.Date == key && m.Slot == slot).ToList();
                var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6 };
                row.Children.Add(new TextBlock { Text = slots[s], Width = 110, VerticalAlignment = VerticalAlignment.Center, Foreground = Ui.Res("TextFillColorSecondaryBrush") });
                foreach (var m in entries)
                {
                    var meal = m;
                    var name = string.IsNullOrEmpty(meal.RecipeUid) ? meal.Name : M.SummaryOf(meal.RecipeUid)?.Name ?? meal.Name;
                    var open = new Button { Content = name };
                    open.Click += (_, _) => { if (!string.IsNullOrEmpty(meal.RecipeUid) && M.SummaryOf(meal.RecipeUid) != null) _w.OpenRecipe(meal.RecipeUid); };
                    var menu = new MenuFlyout();
                    menu.Items.Add(Ui.Item(I18n.T("Entfernen"), () => { M.Meals.Remove(meal); M.SaveDoc("meals"); Refresh(); }, ""));
                    open.ContextFlyout = menu;
                    var remove = Ui.IconButton("", I18n.T("Entfernen"), () => { M.Meals.Remove(meal); M.SaveDoc("meals"); Refresh(); });
                    row.Children.Add(Ui.Row(0, open, remove));
                }
                row.Children.Add(Ui.IconButton("", I18n.T("Gericht einplanen"), () => _ = AddAsync(key, slot)));
                meals.Children.Add(row);
            }
            Grid.SetColumn(meals, 1);
            g.Children.Add(meals);
            col.Children.Add(Ui.Card(g, 12));
        }
        _body.Content = new ScrollViewer { Content = col };
    }

    async Task AddAsync(string date, int slot)
    {
        var pick = await RecipePicker.PickAsync(_w, I18n.T("Gericht einplanen"), allowFreeText: true);
        if (pick == null) return;
        M.Meals.Add(new Meal { Date = date, Slot = slot, RecipeUid = pick.Value.Uid ?? "", Name = pick.Value.Name });
        M.SaveDoc("meals");
        Refresh();
    }

    void WeekToGroceries()
    {
        var keys = Enumerable.Range(0, 7).Select(d => _monday.AddDays(d).ToString("yyyy-MM-dd")).ToHashSet();
        var uids = M.Meals.Where(m => keys.Contains(m.Date) && !string.IsNullOrEmpty(m.RecipeUid)).Select(m => m.RecipeUid).ToList();
        if (uids.Count == 0) { M.Say(I18n.T("In dieser Woche ist nichts geplant")); return; }
        M.AddToGroceries(uids);
    }
}

/// Dialog to choose a recipe by name (or type any dish).
public static class RecipePicker
{
    public static async Task<(string? Uid, string Name)?> PickAsync(MainWindow w, string title, bool allowFreeText = false)
    {
        var recipes = w.Model.Recipes.OrderBy(r => r.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
        var box = new AutoSuggestBox { PlaceholderText = I18n.T("Rezept suchen"), QueryIcon = new SymbolIcon(Symbol.Find) };
        var list = new ListView { Height = 320, SelectionMode = ListViewSelectionMode.Single, DisplayMemberPath = "Name", ItemsSource = recipes };
        box.TextChanged += (s, _) =>
        {
            var q = s.Text.Trim();
            list.ItemsSource = q.Length == 0 ? recipes : recipes.Where(r => r.Name.Contains(q, StringComparison.CurrentCultureIgnoreCase)).ToList();
        };
        var content = Ui.Col(10, box, list);
        if (allowFreeText) content.Children.Add(Ui.Caption(I18n.T("Ohne Auswahl wird der eingegebene Text als Gericht eingetragen.")));
        var d = new ContentDialog
        {
            XamlRoot = w.XamlRootOf, Title = title, Content = content,
            PrimaryButtonText = I18n.T("Hinzufügen"), CloseButtonText = I18n.T("Abbrechen"), DefaultButton = ContentDialogButton.Primary,
        };
        list.DoubleTapped += (_, _) => { d.Hide(); _picked = true; };
        _picked = false;
        d.Opened += (_, _) => box.Focus(FocusState.Programmatic);
        var res = await d.ShowAsync();
        if (res != ContentDialogResult.Primary && !_picked) return null;
        if (list.SelectedItem is Summary s) return (s.Uid, s.Name);
        if (allowFreeText && !string.IsNullOrWhiteSpace(box.Text)) return (null, box.Text.Trim());
        return null;
    }

    static bool _picked;
}
