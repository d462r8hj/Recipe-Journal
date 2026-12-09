// Menus: groups of recipes (e.g. starter, main, dessert) to shop for or plan at once.
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace RecipeJournal;

public sealed class MenusPage : UserControl, IPage
{
    readonly MainWindow _w;
    AppModel M => _w.Model;
    readonly ListView _list = new() { SelectionMode = ListViewSelectionMode.Single, DisplayMemberPath = "Name" };
    readonly ContentControl _detail = new() { HorizontalContentAlignment = HorizontalAlignment.Stretch, VerticalContentAlignment = VerticalAlignment.Stretch };
    bool _updating;

    public MenusPage(MainWindow w)
    {
        _w = w;
        _list.SelectionChanged += (_, _) => { if (_updating) return; M.SelectedMenu = (_list.SelectedItem as RecipeMenu)?.Id; ShowDetail(); };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(_list, I18n.T("Menüs"));

        var left = new Grid { Padding = new Thickness(16, 12, 8, 0), RowSpacing = 10 };
        left.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        left.RowDefinitions.Add(new RowDefinition());
        var head = new Grid();
        head.ColumnDefinitions.Add(new ColumnDefinition());
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.Children.Add(Ui.Subtitle(I18n.T("Menüs")));
        var add = Ui.Button(I18n.T("Neues Menü"), () => _ = NewAsync(), "", accent: true);
        Grid.SetColumn(add, 1);
        head.Children.Add(add);
        left.Children.Add(head);
        Grid.SetRow(_list, 1);
        left.Children.Add(_list);

        var root = new Grid();
        root.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(300) });
        root.ColumnDefinitions.Add(new ColumnDefinition());
        root.Children.Add(left);
        Grid.SetColumn(_detail, 1);
        root.Children.Add(_detail);
        Content = root;
    }

    RecipeMenu? Current => M.Menus.FirstOrDefault(m => m.Id == M.SelectedMenu);

    public void Refresh()
    {
        _updating = true;
        _list.ItemsSource = null;
        _list.ItemsSource = M.Menus;
        if (Current == null) M.SelectedMenu = M.Menus.FirstOrDefault()?.Id;
        _list.SelectedItem = Current;
        _updating = false;
        ShowDetail();
    }

    void ShowDetail()
    {
        var menu = Current;
        if (menu == null)
        {
            _detail.Content = Ui.Empty("", I18n.T("Kein Menü"), I18n.T("Lege links ein Menü an."));
            return;
        }
        var col = Ui.Col(14);
        col.Padding = new Thickness(28, 16, 28, 28);
        col.MaxWidth = 900;
        col.HorizontalAlignment = HorizontalAlignment.Stretch;

        var name = new TextBox { Text = menu.Name, FontSize = 24, BorderThickness = new Thickness(0, 0, 0, 1) };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(name, I18n.T("Name"));
        name.LostFocus += (_, _) => { if (name.Text.Trim() != menu.Name && name.Text.Trim().Length > 0) { menu.Name = name.Text.Trim(); M.SaveDoc("menus"); Refresh(); } };
        col.Children.Add(name);

        var notes = new TextBox { Text = menu.Notes, PlaceholderText = I18n.T("Notizen zum Menü"), AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 60 };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(notes, I18n.T("Notizen zum Menü"));
        notes.LostFocus += (_, _) => { if (notes.Text != menu.Notes) { menu.Notes = notes.Text; M.SaveDoc("menus"); } };
        col.Children.Add(notes);

        var bar = new CommandBar { DefaultLabelPosition = CommandBarDefaultLabelPosition.Right, HorizontalAlignment = HorizontalAlignment.Left, Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent) };
        void Cmd(string label, string glyph, Action a) { var b = new AppBarButton { Label = label, Icon = Ui.Icon(glyph) }; b.Click += (_, _) => a(); bar.PrimaryCommands.Add(b); }
        Cmd(I18n.T("Rezept hinzufügen"), "\uE710", () => _ = AddRecipeAsync(menu));
        Cmd(I18n.T("Zur Einkaufsliste"), "\uE7BF", () => { if (menu.RecipeUids.Count > 0) M.AddToGroceries(menu.RecipeUids); });
        Cmd(I18n.T("Menü einplanen"), "\uE787", () => _ = PlanAsync(menu));
        Cmd(I18n.T("Löschen"), "\uE74D", () => _ = DeleteAsync(menu));
        col.Children.Add(bar);

        if (menu.RecipeUids.Count == 0)
            col.Children.Add(Ui.Card(Ui.Empty("", I18n.T("Leeres Menü"), I18n.T("Füge Rezepte hinzu, z. B. Vorspeise, Hauptgang und Nachtisch."))));
        else
        {
            var items = Ui.Col(4);
            foreach (var uid in menu.RecipeUids.ToList())
            {
                var u = uid;
                var s = M.SummaryOf(u);
                var g = new Grid { ColumnSpacing = 12, Padding = new Thickness(4) };
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                g.ColumnDefinitions.Add(new ColumnDefinition());
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                g.Children.Add(Ui.Letter(s?.Name ?? "?", 40));
                var link = new HyperlinkButton { Content = s?.Name ?? I18n.T("Rezept nicht gefunden"), IsEnabled = s != null, VerticalAlignment = VerticalAlignment.Center };
                link.Click += (_, _) => _w.OpenRecipe(u);
                Grid.SetColumn(link, 1);
                g.Children.Add(link);
                var del = Ui.IconButton("", I18n.T("Aus dem Menü entfernen"), () => { menu.RecipeUids.Remove(u); M.SaveDoc("menus"); ShowDetail(); });
                Grid.SetColumn(del, 2);
                g.Children.Add(del);
                items.Children.Add(g);
            }
            col.Children.Add(Ui.Card(items, 8));
        }
        _detail.Content = new ScrollViewer { Content = col };
    }

    async Task NewAsync()
    {
        var name = await Ui.Prompt(_w.XamlRootOf, I18n.T("Neues Menü"), I18n.T("Name"), I18n.T("Anlegen"));
        if (string.IsNullOrWhiteSpace(name)) return;
        var m = new RecipeMenu { Name = name.Trim() };
        M.Menus.Add(m);
        M.SelectedMenu = m.Id;
        M.SaveDoc("menus");
        Refresh();
    }

    async Task AddRecipeAsync(RecipeMenu menu)
    {
        var pick = await RecipePicker.PickAsync(_w, I18n.T("Rezept hinzufügen"));
        if (pick?.Uid is not { } uid || menu.RecipeUids.Contains(uid)) return;
        menu.RecipeUids.Add(uid);
        M.SaveDoc("menus");
        ShowDetail();
    }

    async Task PlanAsync(RecipeMenu menu)
    {
        if (menu.RecipeUids.Count == 0) return;
        var date = new CalendarDatePicker { Date = DateTimeOffset.Now, Header = I18n.T("Datum") };
        var slot = new ComboBox { Header = I18n.T("Mahlzeit"), ItemsSource = Formats.MealSlots, SelectedIndex = 2 };
        var d = new ContentDialog
        {
            XamlRoot = _w.XamlRootOf, Title = I18n.T("Menü einplanen"), Content = Ui.Col(12, date, slot),
            PrimaryButtonText = I18n.T("Einplanen"), CloseButtonText = I18n.T("Abbrechen"), DefaultButton = ContentDialogButton.Primary,
        };
        if (await d.ShowAsync() != ContentDialogResult.Primary || date.Date == null) return;
        var key = date.Date.Value.ToString("yyyy-MM-dd");
        foreach (var uid in menu.RecipeUids)
            M.Meals.Add(new Meal { Date = key, Slot = Math.Max(0, slot.SelectedIndex), RecipeUid = uid, Name = M.SummaryOf(uid)?.Name ?? "" });
        M.SaveDoc("meals");
        M.Say(I18n.T("Eingeplant"));
    }

    async Task DeleteAsync(RecipeMenu menu)
    {
        if (await Ui.Ask(_w.XamlRootOf, I18n.T("Menü löschen?"), I18n.Tf("„%@“ wird gelöscht. Die Rezepte bleiben erhalten.", menu.Name), I18n.T("Löschen")) != ContentDialogResult.Primary) return;
        M.Menus.Remove(menu);
        M.SelectedMenu = M.Menus.FirstOrDefault()?.Id;
        M.SaveDoc("menus");
        Refresh();
    }
}
