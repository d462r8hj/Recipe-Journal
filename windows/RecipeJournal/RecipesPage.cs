// Recipes: list / compact / grid with search, and the recipe page next to it.
using System.ComponentModel;
using System.Runtime.CompilerServices;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using Windows.System;

namespace RecipeJournal;

/// One row of the list; the photo is loaded in the background.
public sealed class RecipeVm : INotifyPropertyChanged
{
    public Summary S { get; }
    public RecipeVm(Summary s) { S = s; }
    public string Uid => S.Uid;
    public string Name => S.Name;
    public string Letter => string.IsNullOrWhiteSpace(S.Name) ? "?" : S.Name.Trim()[..1].ToUpperInvariant();
    public Brush LetterBrush => new SolidColorBrush(PaletteColor(S.Name));
    public string Stars => S.Rating > 0 ? new string('★', S.Rating) + new string('☆', 5 - S.Rating) : "";
    public Visibility StarsVisibility => S.Rating > 0 ? Visibility.Visible : Visibility.Collapsed;
    public Visibility FavVisibility => S.OnFavorites ? Visibility.Visible : Visibility.Collapsed;
    public string Subtitle
    {
        get
        {
            var parts = new List<string>();
            if (S.Categories.Count > 0) parts.Add(string.Join(", ", S.Categories));
            if (!string.IsNullOrWhiteSpace(S.TotalTime)) parts.Add(S.TotalTime);
            else if (!string.IsNullOrWhiteSpace(S.Servings)) parts.Add(S.Servings);
            return string.Join(" · ", parts);
        }
    }
    public string Servings => string.IsNullOrWhiteSpace(S.Servings) ? "" : I18n.Tf("%@ Portionen", S.Servings);

    ImageSource? _image;
    public ImageSource? Image { get => _image; private set { _image = value; Raise(nameof(Image)); Raise(nameof(LetterVisibility)); } }
    public Visibility LetterVisibility => _image == null ? Visibility.Visible : Visibility.Collapsed;

    public async Task LoadAsync(AppModel m, int width)
    {
        if (!S.HasPhoto) return;
        Image = await m.PhotoAsync(S, width);
    }

    public static Windows.UI.Color PaletteColor(string name)
    {
        var palette = new[] { "#A8896A", "#7FA06A", "#D9694A", "#E0A24A", "#6A8FB0", "#9A74A8", "#6AA89A" };
        var hash = 0;
        foreach (var ch in name) hash = (hash * 31 + ch) & 0x7fffffff;
        return Ui.ParseColor(palette[hash % palette.Length]);
    }

    public event PropertyChangedEventHandler? PropertyChanged;
    void Raise([CallerMemberName] string? n = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(n));
}

public sealed class RecipesPage : UserControl, IPage
{
    readonly MainWindow _w;
    AppModel M => _w.Model;

    readonly Grid _root = new();
    readonly Grid _listPane = new();
    readonly Grid _detailPane = new();
    readonly TextBlock _heading = Ui.Text("", "SubtitleTextBlockStyle", wrap: false);
    readonly TextBlock _count = Ui.Caption("");
    readonly AutoSuggestBox _search = new();
    readonly ListView _list = new();
    readonly GridView _grid = new();
    readonly ContentControl _detailHost = new();
    readonly TimerBar _timers;
    readonly DataTemplate _listTemplate = Template(false);
    readonly DataTemplate _compactTemplate = Template(true);
    readonly DataTemplate _gridTemplate = GridTemplate();
    readonly Button _back;
    List<RecipeVm> _items = new();
    string? _selected;
    bool _updating;
    bool _narrow;
    double _factor = 1;
    string? _factorFor;

    public RecipesPage(MainWindow w)
    {
        _w = w;
        _timers = new TimerBar(w);
        _back = Ui.IconButton("", I18n.T("Zurück zur Liste"), () => { _selected = null; Layout(); ShowDetail(); });

        _root.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(360) });
        _root.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        _root.SizeChanged += (_, e) => { var n = e.NewSize.Width < 720; if (n != _narrow) { _narrow = n; if (!_narrow) AutoSelect(); Layout(); ShowDetail(); } };

        BuildListPane();
        BuildDetailPane();
        Grid.SetColumn(_detailPane, 1);
        _root.Children.Add(_listPane);
        _root.Children.Add(_detailPane);
        Content = _root;
    }

    static DataTemplate Template(bool compact) => (DataTemplate)XamlReader.Load($$"""
        <DataTemplate xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation">
          <Grid Padding="2,{{(compact ? 2 : 6)}}" ColumnSpacing="12" Background="Transparent">
            <Grid.ColumnDefinitions>
              <ColumnDefinition Width="Auto"/><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/>
            </Grid.ColumnDefinitions>
            <Border Width="{{(compact ? 32 : 56)}}" Height="{{(compact ? 32 : 56)}}" CornerRadius="{{(compact ? 6 : 8)}}" Background="{Binding LetterBrush}">
              <Grid>
                <TextBlock Text="{Binding Letter}" Visibility="{Binding LetterVisibility}" Foreground="White" FontSize="{{(compact ? 15 : 24)}}" FontWeight="SemiBold" HorizontalAlignment="Center" VerticalAlignment="Center"/>
                <Image Source="{Binding Image}" Stretch="UniformToFill"/>
              </Grid>
            </Border>
            <StackPanel Grid.Column="1" VerticalAlignment="Center" Spacing="1">
              <TextBlock Text="{Binding Name}" Style="{StaticResource BodyStrongTextBlockStyle}" TextTrimming="CharacterEllipsis"/>
              <TextBlock Text="{Binding Subtitle}" Style="{StaticResource CaptionTextBlockStyle}" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextTrimming="CharacterEllipsis" Visibility="{{(compact ? "Collapsed" : "Visible")}}"/>
              <TextBlock Text="{Binding Stars}" Visibility="{Binding StarsVisibility}" Foreground="#E0A020" FontSize="12"/>
            </StackPanel>
            <FontIcon Grid.Column="2" Glyph="&#xEB51;" FontSize="13" Foreground="#D9694A" Visibility="{Binding FavVisibility}" VerticalAlignment="Center"/>
          </Grid>
        </DataTemplate>
        """);

    static DataTemplate GridTemplate() => (DataTemplate)XamlReader.Load("""
        <DataTemplate xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation">
          <Grid Width="150" Height="164" Background="Transparent">
            <Grid.RowDefinitions><RowDefinition Height="108"/><RowDefinition Height="*"/></Grid.RowDefinitions>
            <Border CornerRadius="8" Background="{Binding LetterBrush}">
              <Grid>
                <TextBlock Text="{Binding Letter}" Visibility="{Binding LetterVisibility}" Foreground="White" FontSize="44" FontWeight="SemiBold" HorizontalAlignment="Center" VerticalAlignment="Center"/>
                <Image Source="{Binding Image}" Stretch="UniformToFill"/>
              </Grid>
            </Border>
            <StackPanel Grid.Row="1" Margin="2,6,2,0">
              <TextBlock Text="{Binding Name}" Style="{StaticResource BodyStrongTextBlockStyle}" TextWrapping="NoWrap" TextTrimming="CharacterEllipsis"/>
              <TextBlock Text="{Binding Stars}" Visibility="{Binding StarsVisibility}" Foreground="#E0A020" FontSize="12"/>
            </StackPanel>
          </Grid>
        </DataTemplate>
        """);

    void BuildListPane()
    {
        _listPane.Padding = new Thickness(16, 12, 8, 0);
        _listPane.RowSpacing = 10;
        _listPane.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        _listPane.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        _listPane.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });

        var newBtn = Ui.Button(I18n.T("Neues Rezept"), NewRecipe, "", accent: true, tip: I18n.T("Neues Rezept anlegen") + " (Ctrl+N)");
        var head = new Grid();
        head.ColumnDefinitions.Add(new ColumnDefinition());
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var titleCol = Ui.Col(0, _heading, _count);
        head.Children.Add(titleCol);
        Grid.SetColumn(newBtn, 1);
        head.Children.Add(newBtn);
        _listPane.Children.Add(head);

        _search.PlaceholderText = I18n.T("Suchen");
        _search.QueryIcon = new SymbolIcon(Symbol.Find);
        _search.TextChanged += (s, e) =>
        {
            if (e.Reason != AutoSuggestionBoxTextChangeReason.UserInput) return;
            M.Search = s.Text;
            M.UpdateSearch();
            Refresh();
        };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(_search, I18n.T("Suchen"));

        var viewBtn = new DropDownButton { Content = Ui.Row(6, Ui.Icon("", 14), new TextBlock { Text = I18n.T("Ansicht") }), Flyout = ViewMenu() };
        var sortBtn = new DropDownButton { Content = Ui.Row(6, Ui.Icon("", 14), new TextBlock { Text = I18n.T("Sortieren") }), Flyout = SortMenu() };
        var bar = Ui.Col(8, _search, Ui.Row(8, viewBtn, sortBtn));
        Grid.SetRow(bar, 1);
        _listPane.Children.Add(bar);

        foreach (var lv in new ListViewBase[] { _list, _grid })
        {
            lv.SelectionMode = ListViewSelectionMode.Single;
            lv.SelectionChanged += OnSelectionChanged;
            lv.KeyDown += OnListKey;
            lv.ContextFlyout = null;
            Grid.SetRow(lv, 2);
            _listPane.Children.Add(lv);
        }
        _grid.Visibility = Visibility.Collapsed;
        _grid.IsItemClickEnabled = false;
        _list.ContextRequested += OnListContext;
        _grid.ContextRequested += OnListContext;
    }

    MenuFlyout ViewMenu()
    {
        var f = new MenuFlyout();
        foreach (var (mode, label) in new[] { (ViewMode.List, I18n.T("Liste")), (ViewMode.Compact, I18n.T("Kompakt")), (ViewMode.Grid, I18n.T("Raster")) })
        {
            var item = new RadioMenuFlyoutItem { Text = label, GroupName = "view", IsChecked = M.View == mode };
            item.Click += (_, _) => { M.View = mode; M.Prefs.ViewMode = mode.ToString(); M.Prefs.Save(); Refresh(); };
            f.Items.Add(item);
        }
        return f;
    }

    MenuFlyout SortMenu()
    {
        var f = new MenuFlyout();
        foreach (var (sort, label) in new[] { (SortOrder.Name, I18n.T("Name")), (SortOrder.Created, I18n.T("Hinzugefügt")), (SortOrder.Rating, I18n.T("Bewertung")), (SortOrder.Time, I18n.T("Gesamtzeit")) })
        {
            var item = new RadioMenuFlyoutItem { Text = label, GroupName = "sort", IsChecked = M.Sort == sort };
            item.Click += (_, _) => { M.Sort = sort; M.Prefs.Sort = sort.ToString(); M.Prefs.Save(); Refresh(); };
            f.Items.Add(item);
        }
        return f;
    }

    void BuildDetailPane()
    {
        _detailPane.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        _detailPane.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        _detailHost.HorizontalContentAlignment = HorizontalAlignment.Stretch;
        _detailHost.VerticalContentAlignment = VerticalAlignment.Stretch;
        _detailPane.Children.Add(_detailHost);
        Grid.SetRow(_timers, 1);
        _detailPane.Children.Add(_timers);
    }

    // ---------- data ----------

    public void Refresh()
    {
        _updating = true;
        _heading.Text = M.Filter.Title;
        var list = M.VisibleRecipes();
        _count.Text = I18n.Tf("%lld Rezepte", list.Count);
        if (M.Search != _search.Text && !_search.FocusState.HasFlag(FocusState.Keyboard)) _search.Text = M.Search;
        _items = list.Select(s => new RecipeVm(s)).ToList();
        var template = M.View switch { ViewMode.Compact => _compactTemplate, ViewMode.Grid => _gridTemplate, _ => _listTemplate };
        var active = M.View == ViewMode.Grid ? (ListViewBase)_grid : _list;
        var other = M.View == ViewMode.Grid ? (ListViewBase)_list : _grid;
        other.Visibility = Visibility.Collapsed;
        other.ItemsSource = null;
        active.Visibility = Visibility.Visible;
        if (active is ListView lv) lv.ItemTemplate = template; else ((GridView)active).ItemTemplate = template;
        active.ItemsSource = _items;
        var thumb = M.View == ViewMode.Grid ? 336 : 112;
        foreach (var vm in _items) _ = vm.LoadAsync(M, thumb);

        if (_selected != null && _items.All(i => i.Uid != _selected)) _selected = null;
        AutoSelect();
        var sel = _items.FirstOrDefault(i => i.Uid == _selected);
        if (sel != null) active.SelectedItem = sel;
        _updating = false;
        Layout();
        ShowDetail();
        _timers.Refresh();
    }

    void AutoSelect() { if (_selected == null && !_narrow && _items.Count > 0) { _selected = _items[0].Uid; var a = M.View == ViewMode.Grid ? (ListViewBase)_grid : _list; _updating = true; a.SelectedItem = _items[0]; _updating = false; } }

    void OnSelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_updating) return;
        if ((sender as ListViewBase)?.SelectedItem is RecipeVm vm && vm.Uid != _selected)
        {
            _selected = vm.Uid;
            Layout();
            ShowDetail();
        }
    }

    void OnListKey(object sender, Microsoft.UI.Xaml.Input.KeyRoutedEventArgs e)
    {
        if (e.Key == VirtualKey.Delete && _selected != null) { DeleteSelected(); e.Handled = true; }
    }

    void OnListContext(UIElement sender, Microsoft.UI.Xaml.Input.ContextRequestedEventArgs e)
    {
        if (_selected == null) return;
        var uid = _selected;
        var menu = new MenuFlyout();
        if (M.InTrash(uid))
        {
            menu.Items.Add(Ui.Item(I18n.T("Wiederherstellen"), () => M.Restore(uid), ""));
        }
        else
        {
            menu.Items.Add(Ui.Item(I18n.T("Kochen"), CookSelected, "\uE768"));
            menu.Items.Add(Ui.Item(I18n.T("Bearbeiten"), EditSelected, ""));
            menu.Items.Add(Ui.Item(I18n.T("Zur Einkaufsliste"), () => M.AddToGroceries(new[] { uid }), ""));
            menu.Items.Add(Ui.Item(M.Settings.Pinned.Contains(uid) ? I18n.T("Lösen") : I18n.T("Anheften"), () => M.TogglePin(uid), ""));
            menu.Items.Add(new MenuFlyoutSeparator());
            menu.Items.Add(Ui.Item(I18n.T("Löschen"), DeleteSelected, ""));
        }
        menu.ShowAt(sender, new Microsoft.UI.Xaml.Controls.Primitives.FlyoutShowOptions { Position = e.TryGetPosition(sender, out var p) ? p : null });
        e.Handled = true;
    }

    void Layout()
    {
        if (_narrow)
        {
            _root.ColumnDefinitions[0].Width = new GridLength(1, GridUnitType.Star);
            _root.ColumnDefinitions[1].Width = new GridLength(0);
            _listPane.Visibility = _selected == null ? Visibility.Visible : Visibility.Collapsed;
            _detailPane.Visibility = _selected == null ? Visibility.Collapsed : Visibility.Visible;
            if (_selected != null)
            {
                _root.ColumnDefinitions[0].Width = new GridLength(0);
                _root.ColumnDefinitions[1].Width = new GridLength(1, GridUnitType.Star);
            }
        }
        else
        {
            _root.ColumnDefinitions[0].Width = new GridLength(360);
            _root.ColumnDefinitions[1].Width = new GridLength(1, GridUnitType.Star);
            _listPane.Visibility = Visibility.Visible;
            _detailPane.Visibility = Visibility.Visible;
        }
    }

    void ShowDetail()
    {
        if (_selected == null || M.SummaryOf(_selected) == null)
        {
            _detailHost.Content = M.Recipes.Count == 0 && M.Filter.Kind != RecipeFilterKind.Trash
                ? Ui.Empty("", I18n.T("Keine Rezepte"), I18n.T("Füge Rezepte hinzu: neues Rezept, Import von Dateien, eine Webseite oder kopierter Text."))
                : Ui.Empty("", I18n.T("Rezept wählen"), I18n.T("Wähle links ein Rezept aus"));
            return;
        }
        if (_factorFor != _selected) { _factor = 1; _factorFor = _selected; }
        _detailHost.Content = new RecipeDetailView(this, _w, _selected, _factor, _narrow ? _back : null);
    }

    public void SetFactor(double f) { _factor = f; ShowDetail(); }

    // ---------- actions (also used by shortcuts) ----------

    public void Select(string uid)
    {
        _selected = uid;
        Refresh();
        var vm = _items.FirstOrDefault(i => i.Uid == uid);
        if (vm != null) (M.View == ViewMode.Grid ? (ListViewBase)_grid : _list).ScrollIntoView(vm);
    }

    public void NewRecipe() => _w.ShowOverlay(new EditorView(_w, M.NewRecipe(), true));

    public void EditSelected()
    {
        if (_selected == null || M.InTrash(_selected)) return;
        var r = M.RecipeForEditing(_selected);
        if (r != null) _w.ShowOverlay(new EditorView(_w, r, false));
    }

    public void CookSelected()
    {
        if (_selected == null || M.InTrash(_selected) || _w.OverlayOpen) return;
        _w.ShowOverlay(new CookView(_w, _selected, _factor));
    }

    public void FocusSearch() => _search.Focus(FocusState.Keyboard);

    public async void DeleteSelected()
    {
        if (_selected == null || _w.OverlayOpen) return;
        var uid = _selected;
        if (M.InTrash(uid))
        {
            var ok = await Ui.Ask(_w.XamlRootOf, I18n.T("Endgültig löschen?"), I18n.T("Das Rezept wird dauerhaft gelöscht."), I18n.T("Endgültig löschen"));
            if (ok == ContentDialogResult.Primary) { _selected = null; M.Purge(uid); }
        }
        else { _selected = null; M.MoveToTrash(uid); }
    }

    public void RefreshTimers() => _timers.Refresh();
}

/// Running kitchen timers as small pills.
public sealed class TimerBar : UserControl
{
    readonly MainWindow _w;
    readonly StackPanel _panel = new() { Orientation = Orientation.Horizontal, Spacing = 8, Margin = new Thickness(16, 6, 16, 10) };

    public TimerBar(MainWindow w)
    {
        _w = w;
        Content = new ScrollViewer { HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, VerticalScrollMode = ScrollMode.Disabled, Content = _panel };
    }

    public void Refresh()
    {
        var timers = _w.Model.Timers;
        Visibility = timers.Count == 0 ? Visibility.Collapsed : Visibility.Visible;
        _panel.Children.Clear();
        foreach (var t in timers)
        {
            var id = t.Id;
            var done = t.Left <= 0;
            var label = new TextBlock { Text = $"{t.Label}  {t.Clock}", VerticalAlignment = VerticalAlignment.Center, Style = Ui.Sty("BodyStrongTextBlockStyle") };
            var toggle = Ui.IconButton(t.Running ? "" : "", t.Running ? I18n.T("Pause") : I18n.T("Fortsetzen"), () => { _w.Model.ToggleTimer(id); Refresh(); });
            var remove = Ui.IconButton("", I18n.T("Entfernen"), () => _w.Model.RemoveTimer(id));
            var row = Ui.Row(4, label, done ? new Border() : toggle, remove);
            _panel.Children.Add(new Border
            {
                Padding = new Thickness(12, 2, 4, 2),
                CornerRadius = new CornerRadius(8),
                Background = done ? Ui.Res("SystemFillColorCautionBackgroundBrush") : Ui.Res("CardBackgroundFillColorDefaultBrush"),
                BorderBrush = Ui.Res("CardStrokeColorDefaultBrush"),
                BorderThickness = new Thickness(1),
                Child = row,
            });
        }
    }
}
