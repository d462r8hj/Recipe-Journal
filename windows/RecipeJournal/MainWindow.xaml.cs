// Main window: navigation like the Mac sidebar, pages, overlays (editor, cooking mode, welcome),
// keyboard shortcuts, drag and drop, timers.
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.WindowsRuntime;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.ApplicationModel.DataTransfer;
using Windows.Graphics.Imaging;
using Windows.Storage.Streams;
using Windows.System;
using DispatcherQueueTimer = Microsoft.UI.Dispatching.DispatcherQueueTimer;

namespace RecipeJournal;

public sealed partial class MainWindow : Window
{
    public readonly AppModel Model = AppModel.Shared;
    readonly Dictionary<string, UIElement> _pages = new();
    RecipesPage? _recipes;
    string _section = "recipes";
    string _categoryKey = "";
    bool _navReady;
    bool _syncingNav;
    readonly DispatcherQueueTimer _ticker;
    readonly DispatcherQueueTimer _poller;
    DispatcherQueueTimer? _toastTimer;
    readonly string? _shot = App.Screenshot;

    public IntPtr Hwnd => WinRT.Interop.WindowNative.GetWindowHandle(this);
    public XamlRoot XamlRootOf => Root.XamlRoot;

    public MainWindow()
    {
        InitializeComponent();
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        AppWindow.Resize(new Windows.Graphics.SizeInt32(1360, 860));
        AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "Assets", "app.ico"));
        Title = "Recipe-Journal";
        ApplyTheme();

        Model.Toast += Say;
        Model.DataChanged += OnDataChanged;
        Model.TimerFinished += OnTimerFinished;
        TryRegisterNotifications();

        // keyboard shortcuts (Windows conventions)
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.N, VirtualKeyModifiers.Control, NewRecipe));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.F, VirtualKeyModifiers.Control, FocusSearch));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.E, VirtualKeyModifiers.Control, () => _recipes?.EditSelected()));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.O, VirtualKeyModifiers.Control, ChooseCookbook));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.I, VirtualKeyModifiers.Control, () => _ = ImportFilesAsync()));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.F5, VirtualKeyModifiers.None, Reload));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.R, VirtualKeyModifiers.Control, Reload));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.F11, VirtualKeyModifiers.None, () => _recipes?.CookSelected()));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.F1, VirtualKeyModifiers.None, () => _ = ShowShortcutsAsync()));
        Root.KeyboardAccelerators.Add(Ui.Accel(VirtualKey.Escape, VirtualKeyModifiers.None, OnEscape));

        _ticker = DispatcherQueue.CreateTimer();
        _ticker.Interval = TimeSpan.FromSeconds(1);
        _ticker.Tick += (_, _) => { if (Model.Tick()) _recipes?.RefreshTimers(); };
        _ticker.Start();

        _poller = DispatcherQueue.CreateTimer();
        _poller.Interval = TimeSpan.FromSeconds(3);
        _poller.Tick += (_, _) => { if (Overlay.Visibility != Visibility.Visible && Model.Poll()) Say(I18n.Tf("Änderungen aus %@ geladen", Model.Status.Service ?? "")); };

        Root.Loaded += async (_, _) => await StartAsync();
        Closed += (_, _) => { _ticker.Stop(); _poller.Stop(); };
    }

    // ---------- start ----------

    async Task StartAsync()
    {
        Model.Start(App.Demo);
        BuildNav();
        if (!Model.Status.Open) ShowOnboarding();
        else if (App.Files.Count > 0) await Model.ImportAsync(App.Files);
        ShowSection("recipes");
        if (!App.Demo) _poller.Start();
        if (_shot != null) await CaptureAsync(_shot);
    }

    public void ShowInBackground()
    {
        AppWindow.Show(false); // shown, but without taking the focus
        SetWindowPos(Hwnd, new IntPtr(1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
    }

    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);

    async Task CaptureAsync(string path)
    {
        var view = Environment.GetEnvironmentVariable("RECIPE_JOURNAL_VIEW") ?? "";
        await Task.Delay(800);
        switch (view)
        {
            case "groceries": SelectNav("groceries"); break;
            case "pantry": SelectNav("pantry"); break;
            case "meals": SelectNav("meals"); break;
            case "menus": SelectNav("menus"); break;
            case "share": SelectNav("share"); break;
            case "settings": Nav.SelectedItem = Nav.SettingsItem; break;
            case "edit": _recipes?.EditSelected(); break;
            case "cook": _recipes?.CookSelected(); break;
            case "grid": Model.View = ViewMode.Grid; _recipes?.Refresh(); break;
            case "dark": ((FrameworkElement)Content).RequestedTheme = ElementTheme.Dark; break;
        }
        await Task.Delay(1800);
        // Mica is transparent for RenderTargetBitmap: paint the base colour for the picture.
        Root.Background = Ui.Res("SolidBackgroundFillColorBaseBrush");
        await Task.Delay(300);
        var rtb = new RenderTargetBitmap();
        await rtb.RenderAsync(Root);
        var pixels = await rtb.GetPixelsAsync();
        Directory.CreateDirectory(Path.GetDirectoryName(Path.GetFullPath(path))!);
        using var stream = new InMemoryRandomAccessStream();
        var enc = await BitmapEncoder.CreateAsync(BitmapEncoder.PngEncoderId, stream);
        enc.SetPixelData(BitmapPixelFormat.Bgra8, BitmapAlphaMode.Premultiplied, (uint)rtb.PixelWidth, (uint)rtb.PixelHeight, 96, 96, pixels.ToArray());
        await enc.FlushAsync();
        stream.Seek(0);
        var bytes = new byte[stream.Size];
        using (var reader = new DataReader(stream)) { await reader.LoadAsync((uint)stream.Size); reader.ReadBytes(bytes); }
        await File.WriteAllBytesAsync(path, bytes);
        Application.Current.Exit();
    }

    void ApplyTheme()
    {
        if (Content is FrameworkElement fe)
            fe.RequestedTheme = Model.Prefs.Theme switch { "Light" => ElementTheme.Light, "Dark" => ElementTheme.Dark, _ => ElementTheme.Default };
    }

    public void SetTheme(string theme)
    {
        Model.Prefs.Theme = theme;
        Model.Prefs.Save();
        ApplyTheme();
    }

    // ---------- navigation ----------

    void Nav_Loaded(object sender, RoutedEventArgs e) { _navReady = true; }

    NavigationViewItem NavItem(string label, string glyph, string tag) => new() { Content = label, Tag = tag, Icon = Ui.Icon(glyph) };

    void BuildNav()
    {
        _syncingNav = true;
        var selected = (Nav.SelectedItem as NavigationViewItem)?.Tag as string;
        Nav.MenuItems.Clear();
        var recipes = NavItem(I18n.T("Rezepte"), "", "recipes");
        recipes.IsExpanded = true;
        recipes.MenuItems.Add(NavItem(I18n.T("Alle Rezepte"), "", "f:All"));
        recipes.MenuItems.Add(NavItem(I18n.T("Neueste"), "", "f:Newest"));
        recipes.MenuItems.Add(NavItem(I18n.T("Am besten bewertet"), "", "f:TopRated"));
        recipes.MenuItems.Add(NavItem(I18n.T("Favoriten"), "", "f:Favorites"));
        recipes.MenuItems.Add(NavItem(I18n.T("Unkategorisiert"), "", "f:Uncategorized"));
        recipes.MenuItems.Add(NavItem(I18n.T("Papierkorb"), "", "f:Trash"));
        foreach (var c in Model.Categories)
            recipes.MenuItems.Add(NavItem(c.Name, "", "c:" + c.Name));
        Nav.MenuItems.Add(recipes);
        Nav.MenuItems.Add(new NavigationViewItemSeparator());
        Nav.MenuItems.Add(NavItem(I18n.T("Einkaufsliste"), "", "groceries"));
        Nav.MenuItems.Add(NavItem(I18n.T("Vorratskammer"), "", "pantry"));
        Nav.MenuItems.Add(NavItem(I18n.T("Speiseplaner"), "", "meals"));
        Nav.MenuItems.Add(NavItem(I18n.T("Menüs"), "", "menus"));
        Nav.MenuItems.Add(NavItem(I18n.T("Teilen & Import"), "", "share"));
        Nav.FooterMenuItems.Clear();
        if (Nav.SettingsItem is NavigationViewItem s) s.Content = I18n.T("Einstellungen");
        _categoryKey = string.Join("|", Model.Categories.Select(c => c.Name));
        // keep the current selection
        var tag = selected ?? "f:All";
        SelectByTag(Nav.MenuItems, tag);
        _syncingNav = false;
    }

    bool SelectByTag(IList<object> items, string tag)
    {
        foreach (var o in items)
        {
            if (o is not NavigationViewItem i) continue;
            if (i.Tag as string == tag) { Nav.SelectedItem = i; return true; }
            if (SelectByTag(i.MenuItems, tag)) return true;
        }
        return false;
    }

    void SelectNav(string tag) { SelectByTag(Nav.MenuItems, tag); }

    void Nav_SelectionChanged(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
    {
        if (_syncingNav) return;
        if (args.IsSettingsSelected) { ShowSection("settings"); return; }
        if (args.SelectedItem is not NavigationViewItem item || item.Tag is not string tag) return;
        if (tag == "recipes") { SelectByTag(Nav.MenuItems, "f:All"); return; }
        if (tag.StartsWith("f:"))
        {
            Model.Filter = new(Enum.Parse<RecipeFilterKind>(tag[2..]));
            ShowSection("recipes");
            _recipes?.Refresh();
        }
        else if (tag.StartsWith("c:"))
        {
            Model.Filter = new(RecipeFilterKind.Category, tag[2..]);
            ShowSection("recipes");
            _recipes?.Refresh();
        }
        else ShowSection(tag);
    }

    public void ShowSection(string section)
    {
        _section = section;
        if (!_pages.TryGetValue(section, out var page))
        {
            page = section switch
            {
                "recipes" => _recipes = new RecipesPage(this),
                "groceries" => new GroceriesPage(this),
                "pantry" => new PantryPage(this),
                "meals" => new MealPlanPage(this),
                "menus" => new MenusPage(this),
                "share" => new SharePage(this),
                _ => new SettingsPage(this),
            };
            _pages[section] = page;
        }
        Host.Content = page;
        (page as IPage)?.Refresh();
    }

    /// Open a recipe from another page (menus, meal plan, groceries).
    public void OpenRecipe(string uid)
    {
        Model.Filter = new(RecipeFilterKind.All);
        Model.Search = "";
        SelectNav("f:All");
        ShowSection("recipes");
        _recipes?.Select(uid);
    }

    void OnDataChanged()
    {
        DispatcherQueue.TryEnqueue(() =>
        {
            if (string.Join("|", Model.Categories.Select(c => c.Name)) != _categoryKey) BuildNav();
            (Host.Content as IPage)?.Refresh();
        });
    }

    // ---------- overlays ----------

    public void ShowOverlay(UIElement content)
    {
        Overlay.Children.Clear();
        Overlay.Children.Add(content);
        Overlay.Visibility = Visibility.Visible;
    }

    public void HideOverlay()
    {
        Overlay.Children.Clear();
        Overlay.Visibility = Visibility.Collapsed;
    }

    public bool OverlayOpen => Overlay.Visibility == Visibility.Visible;

    void OnEscape()
    {
        if (Overlay.Children.FirstOrDefault() is IOverlay o) o.OnEscape();
    }

    void ShowOnboarding() => ShowOverlay(new OnboardingView(this));

    // ---------- shortcuts ----------

    void NewRecipe()
    {
        if (OverlayOpen) return;
        ShowSection("recipes");
        _recipes?.NewRecipe();
    }

    void FocusSearch()
    {
        if (OverlayOpen) return;
        ShowSection("recipes");
        _recipes?.FocusSearch();
    }

    void Reload()
    {
        try { Core.Call(new { cmd = "rescan" }); } catch { }
        Model.ReloadAll();
        Say(I18n.T("Synchronisiert"));
    }

    public void ChooseCookbook() => _ = ChooseCookbookAsync(false);

    public async Task ChooseCookbookAsync(bool copy)
    {
        var path = await Pickers.PickFolderAsync(this, I18n.T("Ordner für Rezepte wählen"));
        if (path != null) Model.OpenCookbook(path, copy);
        if (Model.Status.Open) HideOverlay();
    }

    public async Task ImportFilesAsync()
    {
        var files = await Pickers.PickFilesAsync(this, new[] { ".json", ".md", ".cook", ".html", ".htm", ".paprikarecipes", ".paprikarecipe", ".zip", ".db", ".sqlite" });
        await ImportAsync(files);
    }

    public async Task ImportFolderAsync()
    {
        var path = await Pickers.PickFolderAsync(this, I18n.T("Ordner importieren …"));
        if (path != null) await ImportAsync(new[] { path });
    }

    public async Task ImportAsync(IEnumerable<string> paths)
    {
        var list = paths.ToList();
        if (list.Count == 0) return;
        SetBusy(I18n.T("Importiere …"));
        var report = await Model.ImportAsync(list);
        SetBusy(null);
        if (report != null && report.Added + report.Updated == 1 && !string.IsNullOrEmpty(report.Last)) OpenRecipe(report.Last);
    }

    async Task ShowShortcutsAsync()
    {
        var rows = new (string, string)[]
        {
            ("Ctrl+N", I18n.T("Neues Rezept anlegen")),
            ("Ctrl+F", I18n.T("Suche fokussieren")),
            ("Ctrl+E", I18n.T("Ausgewähltes Rezept bearbeiten")),
            ("F11", I18n.T("Ausgewähltes Rezept kochen")),
            ("Del", I18n.T("In den Papierkorb legen")),
            ("Ctrl+I", I18n.T("Dateien importieren")),
            ("Ctrl+O", I18n.T("Ordner wählen …")),
            ("F5", I18n.T("Synchronisiert")),
            ("Ctrl+S / Esc", I18n.T("Rezept sichern / abbrechen")),
            ("F1", I18n.T("Tastenkürzel")),
        };
        var grid = new Grid { ColumnSpacing = 24, RowSpacing = 6 };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition());
        for (int i = 0; i < rows.Length; i++)
        {
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var key = Ui.Text(rows[i].Item1, "BodyStrongTextBlockStyle");
            var what = Ui.Text(rows[i].Item2);
            Grid.SetRow(key, i); Grid.SetRow(what, i); Grid.SetColumn(what, 1);
            grid.Children.Add(key); grid.Children.Add(what);
        }
        await new ContentDialog { XamlRoot = Root.XamlRoot, Title = I18n.T("Tastenkürzel"), Content = grid, CloseButtonText = I18n.T("Schließen") }.ShowAsync();
    }

    // ---------- feedback ----------

    public void Say(string text)
    {
        DispatcherQueue.TryEnqueue(() =>
        {
            ToastText.Text = text;
            ToastBar.Visibility = Visibility.Visible;
            _toastTimer?.Stop();
            _toastTimer = DispatcherQueue.CreateTimer();
            _toastTimer.Interval = TimeSpan.FromSeconds(3.5);
            _toastTimer.IsRepeating = false;
            _toastTimer.Tick += (_, _) => ToastBar.Visibility = Visibility.Collapsed;
            _toastTimer.Start();
        });
    }

    public void SetBusy(string? text)
    {
        Busy.Visibility = text == null ? Visibility.Collapsed : Visibility.Visible;
        BusyText.Text = text ?? "";
    }

    void TryRegisterNotifications()
    {
        try { Microsoft.Windows.AppNotifications.AppNotificationManager.Default.Register(); } catch { }
    }

    void OnTimerFinished(string label)
    {
        DispatcherQueue.TryEnqueue(() =>
        {
            Say($"{I18n.T("Timer abgelaufen")}: {label}");
            try
            {
                var n = new Microsoft.Windows.AppNotifications.Builder.AppNotificationBuilder()
                    .AddText(I18n.T("Timer abgelaufen"))
                    .AddText(label)
                    .SetScenario(Microsoft.Windows.AppNotifications.Builder.AppNotificationScenario.Alarm)
                    .BuildNotification();
                Microsoft.Windows.AppNotifications.AppNotificationManager.Default.Show(n);
            }
            catch { }
            _recipes?.RefreshTimers();
        });
    }

    // ---------- drag and drop ----------

    void Root_DragOver(object sender, DragEventArgs e)
    {
        if (e.DataView.Contains(StandardDataFormats.StorageItems))
        {
            e.AcceptedOperation = DataPackageOperation.Copy;
            e.DragUIOverride.Caption = I18n.T("Loslassen zum Importieren");
        }
    }

    async void Root_Drop(object sender, DragEventArgs e)
    {
        if (!e.DataView.Contains(StandardDataFormats.StorageItems)) return;
        var items = await e.DataView.GetStorageItemsAsync();
        await ImportAsync(items.Select(i => i.Path).Where(p => !string.IsNullOrEmpty(p)));
    }
}

public interface IPage { void Refresh(); }
public interface IOverlay { void OnEscape(); }
