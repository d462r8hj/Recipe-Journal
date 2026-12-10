// Pantry: what is at home, with quantity and best-before date.
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Windows.System;

namespace RecipeJournal;

public sealed class PantryPage : UserControl, IPage
{
    readonly MainWindow _w;
    AppModel M => _w.Model;
    readonly TextBox _add = new() { PlaceholderText = I18n.T("Vorrat hinzufügen, z. B. „1 kg Mehl“") };
    readonly ContentControl _body = new() { HorizontalContentAlignment = HorizontalAlignment.Stretch, VerticalContentAlignment = VerticalAlignment.Stretch };
    readonly ToggleSwitch _onlyMissing = new() { OffContent = I18n.T("Alles zeigen"), OnContent = I18n.T("Nur Fehlendes") };

    public PantryPage(MainWindow w)
    {
        _w = w;
        _add.KeyDown += (_, e) => { if (e.Key == VirtualKey.Enter) { Add(); e.Handled = true; } };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(_add, I18n.T("Vorrat hinzufügen"));
        _onlyMissing.Toggled += (_, _) => Refresh();

        var header = new Grid { ColumnSpacing = 8 };
        header.ColumnDefinitions.Add(new ColumnDefinition());
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.Children.Add(Ui.Title(I18n.T("Vorratskammer")));
        var shop = Ui.Button(I18n.T("Fehlendes auf die Einkaufsliste"), MissingToGroceries, "");
        Grid.SetColumn(_onlyMissing, 1); Grid.SetColumn(shop, 2);
        header.Children.Add(_onlyMissing); header.Children.Add(shop);

        var addRow = new Grid { ColumnSpacing = 8 };
        addRow.ColumnDefinitions.Add(new ColumnDefinition());
        addRow.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var addBtn = Ui.Button(I18n.T("Hinzufügen"), Add, "", accent: true);
        Grid.SetColumn(addBtn, 1);
        addRow.Children.Add(_add); addRow.Children.Add(addBtn);

        var root = new Grid { Padding = new Thickness(28, 16, 28, 0), RowSpacing = 14, MaxWidth = 900 };
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition());
        root.Children.Add(header);
        Grid.SetRow(addRow, 1); root.Children.Add(addRow);
        Grid.SetRow(_body, 2); root.Children.Add(_body);
        Content = root;
    }

    public void Refresh()
    {
        var items = M.Pantry.Where(p => _onlyMissing.IsOn ? !p.InStock : true).ToList();
        if (items.Count == 0)
        {
            _body.Content = Ui.Empty("", I18n.T("Keine Vorräte"), I18n.T("Trage ein, was du zu Hause hast – so weißt du beim Einkaufen, was fehlt."));
            return;
        }
        var order = M.Aisles();
        var col = Ui.Col(14);
        col.Padding = new Thickness(0, 0, 0, 24);
        var today = DateTime.Today;
        foreach (var group in items.GroupBy(i => string.IsNullOrEmpty(i.Aisle) ? I18n.T("Sonstiges") : i.Aisle)
                     .OrderBy(g => { var k = order.IndexOf(g.Key); return k < 0 ? int.MaxValue : k; }))
        {
            var card = Ui.Col(6, new TextBlock { Text = I18n.T(group.Key), Style = Ui.Sty("BodyStrongTextBlockStyle"), Foreground = Ui.Res("AccentTextFillColorPrimaryBrush") });
            foreach (var p in group.OrderBy(i => i.Name, StringComparer.CurrentCultureIgnoreCase))
            {
                var item = p;
                var g = new Grid { ColumnSpacing = 10 };
                g.ColumnDefinitions.Add(new ColumnDefinition());
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(120) });
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                var cb = new CheckBox { Content = item.Name, IsChecked = item.InStock };
                ToolTipService.SetToolTip(cb, I18n.T("Vorrätig"));
                cb.Click += (_, _) => { item.InStock = cb.IsChecked == true; M.SaveDoc("pantry"); };
                var qty = new TextBox { Text = item.Quantity, PlaceholderText = I18n.T("Menge") };
                Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(qty, I18n.T("Menge"));
                qty.LostFocus += (_, _) => { if (qty.Text != item.Quantity) { item.Quantity = qty.Text.Trim(); M.SaveDoc("pantry"); } };
                var date = new CalendarDatePicker { PlaceholderText = I18n.T("Haltbar bis"), IsTodayHighlighted = true };
                if (DateTime.TryParse(item.Expires, out var d))
                {
                    date.Date = d;
                    if (d < today) date.BorderBrush = Ui.Res("SystemFillColorCriticalBrush");
                }
                Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(date, I18n.T("Haltbar bis"));
                date.DateChanged += (_, e) => { item.Expires = e.NewDate?.ToString("yyyy-MM-dd") ?? ""; M.SaveDoc("pantry"); };
                var del = Ui.IconButton("", I18n.T("Entfernen"), () => { M.Pantry.Remove(item); M.SaveDoc("pantry"); Refresh(); });
                Grid.SetColumn(qty, 1); Grid.SetColumn(date, 2); Grid.SetColumn(del, 3);
                g.Children.Add(cb); g.Children.Add(qty); g.Children.Add(date); g.Children.Add(del);
                card.Children.Add(g);
            }
            col.Children.Add(Ui.Card(card, 12));
        }
        _body.Content = new ScrollViewer { Content = col };
    }

    void Add()
    {
        var line = _add.Text.Trim();
        if (line.Length == 0) return;
        var (q, rest) = M.Quantity(line);
        var name = string.IsNullOrWhiteSpace(rest) ? line : rest;
        M.Pantry.Add(new PantryItem { Name = name, Quantity = q, Aisle = M.AisleFor(name) });
        M.SaveDoc("pantry");
        _add.Text = "";
        Refresh();
    }

    void MissingToGroceries()
    {
        var missing = M.Pantry.Where(p => !p.InStock).ToList();
        if (missing.Count == 0) { M.Say(I18n.T("Es fehlt nichts")); return; }
        if (M.Groceries.Count == 0) M.Groceries.Add(new GroceryList { Name = I18n.T("Einkaufsliste") });
        var list = M.Groceries.FirstOrDefault(g => g.Id == M.SelectedList) ?? M.Groceries[0];
        foreach (var p in missing)
            if (!list.Items.Any(i => !i.Checked && string.Equals(i.Name, p.Name, StringComparison.CurrentCultureIgnoreCase)))
                list.Items.Add(new GroceryItem { Name = p.Name, Aisle = p.Aisle });
        M.SaveDoc("groceries");
        M.Say(I18n.Tf("%lld Zutaten auf die Einkaufsliste gesetzt", missing.Count));
    }
}
