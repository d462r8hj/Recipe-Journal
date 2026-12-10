// Shopping lists: several lists, items grouped by aisle, tick off, add from text.
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Windows.ApplicationModel.DataTransfer;
using Windows.System;

namespace RecipeJournal;

public sealed class GroceriesPage : UserControl, IPage
{
    readonly MainWindow _w;
    AppModel M => _w.Model;
    readonly ComboBox _lists = new() { MinWidth = 220 };
    readonly TextBox _add = new() { PlaceholderText = I18n.T("Artikel hinzufügen, z. B. „2 Zwiebeln“") };
    readonly StackPanel _items = new() { Spacing = 14 };
    readonly ContentControl _body = new() { HorizontalContentAlignment = HorizontalAlignment.Stretch, VerticalContentAlignment = VerticalAlignment.Stretch };
    bool _updating;

    public GroceriesPage(MainWindow w)
    {
        _w = w;
        _lists.DisplayMemberPath = "Name";
        _lists.SelectionChanged += (_, _) => { if (_updating) return; M.SelectedList = (_lists.SelectedItem as GroceryList)?.Id; Fill(); };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(_lists, I18n.T("Einkaufsliste"));
        _add.KeyDown += (_, e) => { if (e.Key == VirtualKey.Enter) { AddItem(); e.Handled = true; } };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(_add, I18n.T("Artikel hinzufügen"));

        var more = new MenuFlyout();
        more.Items.Add(Ui.Item(I18n.T("Neue Liste …"), () => _ = NewListAsync(), ""));
        more.Items.Add(Ui.Item(I18n.T("Liste umbenennen …"), () => _ = RenameAsync(), ""));
        more.Items.Add(Ui.Item(I18n.T("Aus Text hinzufügen …"), () => _ = FromTextAsync(), ""));
        more.Items.Add(Ui.Item(I18n.T("Als Text kopieren"), CopyText, "", VirtualKey.C, VirtualKeyModifiers.Control | VirtualKeyModifiers.Shift));
        more.Items.Add(new MenuFlyoutSeparator());
        more.Items.Add(Ui.Item(I18n.T("Liste löschen"), () => _ = DeleteListAsync(), ""));

        var header = new Grid { ColumnSpacing = 8 };
        header.ColumnDefinitions.Add(new ColumnDefinition());
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.Children.Add(Ui.Title(I18n.T("Einkaufsliste")));
        var clear = Ui.Button(I18n.T("Erledigte entfernen"), ClearChecked, "");
        var moreBtn = new DropDownButton { Content = I18n.T("Mehr"), Flyout = more };
        Grid.SetColumn(_lists, 1); Grid.SetColumn(clear, 2); Grid.SetColumn(moreBtn, 3);
        header.Children.Add(_lists); header.Children.Add(clear); header.Children.Add(moreBtn);

        var addRow = new Grid { ColumnSpacing = 8 };
        addRow.ColumnDefinitions.Add(new ColumnDefinition());
        addRow.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var addBtn = Ui.Button(I18n.T("Hinzufügen"), AddItem, "", accent: true);
        Grid.SetColumn(addBtn, 1);
        addRow.Children.Add(_add); addRow.Children.Add(addBtn);

        var root = new Grid { Padding = new Thickness(28, 16, 28, 0), RowSpacing = 14, MaxWidth = 900, HorizontalAlignment = HorizontalAlignment.Stretch };
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition());
        root.Children.Add(header);
        Grid.SetRow(addRow, 1); root.Children.Add(addRow);
        Grid.SetRow(_body, 2); root.Children.Add(_body);
        Content = root;
    }

    GroceryList? Current => M.Groceries.FirstOrDefault(g => g.Id == M.SelectedList) ?? M.Groceries.FirstOrDefault();

    public void Refresh()
    {
        if (M.Groceries.Count == 0)
        {
            M.Groceries.Add(new GroceryList { Name = I18n.T("Einkaufsliste") });
            M.SaveDoc("groceries");
        }
        _updating = true;
        _lists.ItemsSource = null;
        _lists.ItemsSource = M.Groceries;
        _lists.SelectedItem = Current;
        _updating = false;
        Fill();
    }

    void Fill()
    {
        var list = Current;
        _items.Children.Clear();
        if (list == null || list.Items.Count == 0)
        {
            _body.Content = Ui.Empty("", I18n.T("Die Liste ist leer"), I18n.T("Füge Artikel oben hinzu oder setze die Zutaten eines Rezepts auf die Liste."));
            return;
        }
        var order = M.Aisles();
        foreach (var group in list.Items.GroupBy(i => string.IsNullOrEmpty(i.Aisle) ? I18n.T("Sonstiges") : i.Aisle)
                     .OrderBy(g => { var k = order.IndexOf(g.Key); return k < 0 ? int.MaxValue : k; }))
        {
            var col = Ui.Col(2, new TextBlock { Text = I18n.T(group.Key), Style = Ui.Sty("BodyStrongTextBlockStyle"), Foreground = Ui.Res("AccentTextFillColorPrimaryBrush") });
            foreach (var item in group.OrderBy(i => i.Checked))
            {
                var it = item;
                var text = string.IsNullOrEmpty(it.Quantity) ? it.Name : $"{it.Quantity} {it.Name}";
                var tb = new TextBlock { Text = text, TextWrapping = TextWrapping.Wrap };
                if (it.Checked) { tb.Opacity = 0.5; tb.TextDecorations = Windows.UI.Text.TextDecorations.Strikethrough; }
                var label = Ui.Col(0, tb);
                if (!string.IsNullOrEmpty(it.Recipe)) label.Children.Add(Ui.Caption(it.Recipe));
                var cb = new CheckBox { Content = label, IsChecked = it.Checked };
                cb.Click += (_, _) => { it.Checked = cb.IsChecked == true; M.SaveDoc("groceries"); Fill(); };
                var g = new Grid();
                g.ColumnDefinitions.Add(new ColumnDefinition());
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                g.Children.Add(cb);
                var del = Ui.IconButton("", I18n.T("Entfernen"), () => { list.Items.Remove(it); M.SaveDoc("groceries"); Fill(); });
                Grid.SetColumn(del, 1);
                g.Children.Add(del);
                col.Children.Add(g);
            }
            _items.Children.Add(Ui.Card(col, 12));
        }
        _items.Padding = new Thickness(0, 0, 0, 24);
        _body.Content = new ScrollViewer { Content = _items };
    }

    void AddItem()
    {
        var line = _add.Text.Trim();
        var list = Current;
        if (line.Length == 0 || list == null) return;
        var (q, rest) = M.Quantity(line);
        var name = string.IsNullOrWhiteSpace(rest) ? line : rest;
        list.Items.Add(new GroceryItem { Name = name, Quantity = q, Aisle = M.AisleFor(name) });
        M.SaveDoc("groceries");
        _add.Text = "";
        Fill();
    }

    void ClearChecked()
    {
        var list = Current;
        if (list == null) return;
        var n = list.Items.RemoveAll(i => i.Checked);
        if (n == 0) return;
        M.SaveDoc("groceries");
        Fill();
    }

    async Task NewListAsync()
    {
        var name = await Ui.Prompt(_w.XamlRootOf, I18n.T("Neue Liste"), I18n.T("Name"), I18n.T("Anlegen"));
        if (string.IsNullOrWhiteSpace(name)) return;
        var l = new GroceryList { Name = name.Trim() };
        M.Groceries.Add(l);
        M.SelectedList = l.Id;
        M.SaveDoc("groceries");
        Refresh();
    }

    async Task RenameAsync()
    {
        var list = Current;
        if (list == null) return;
        var name = await Ui.Prompt(_w.XamlRootOf, I18n.T("Liste umbenennen"), I18n.T("Name"), I18n.T("Umbenennen"), list.Name);
        if (string.IsNullOrWhiteSpace(name)) return;
        list.Name = name.Trim();
        M.SaveDoc("groceries");
        Refresh();
    }

    async Task DeleteListAsync()
    {
        var list = Current;
        if (list == null) return;
        if (await Ui.Ask(_w.XamlRootOf, I18n.T("Liste löschen?"), I18n.Tf("„%@“ und alle Artikel darauf werden gelöscht.", list.Name), I18n.T("Löschen")) != ContentDialogResult.Primary) return;
        M.Groceries.Remove(list);
        M.SelectedList = M.Groceries.FirstOrDefault()?.Id;
        M.SaveDoc("groceries");
        Refresh();
    }

    async Task FromTextAsync()
    {
        var text = await Ui.Prompt(_w.XamlRootOf, I18n.T("Aus Text hinzufügen"), I18n.T("Eine Zutat pro Zeile"), I18n.T("Hinzufügen"), multiline: true,
            message: I18n.T("Füge eine Liste ein, z. B. aus einer Nachricht oder Notiz."));
        var list = Current;
        if (string.IsNullOrWhiteSpace(text) || list == null) return;
        List<string> names;
        try { names = Core.List<string>(new { cmd = "list_items", text }); } catch { names = text.Split('\n').Select(s => s.Trim()).Where(s => s.Length > 0).ToList(); }
        foreach (var line in names)
        {
            var (q, rest) = M.Quantity(line);
            var name = string.IsNullOrWhiteSpace(rest) ? line : rest;
            list.Items.Add(new GroceryItem { Name = name, Quantity = q, Aisle = M.AisleFor(name) });
        }
        M.SaveDoc("groceries");
        M.Say(I18n.Tf("%lld Artikel hinzugefügt", names.Count));
        Fill();
    }

    void CopyText()
    {
        var list = Current;
        if (list == null) return;
        var lines = list.Items.Where(i => !i.Checked).Select(i => "- " + (string.IsNullOrEmpty(i.Quantity) ? i.Name : $"{i.Quantity} {i.Name}"));
        var dp = new DataPackage();
        dp.SetText(list.Name + "\n" + string.Join("\n", lines));
        Clipboard.SetContent(dp);
        M.Say(I18n.T("In die Zwischenablage kopiert"));
    }
}
