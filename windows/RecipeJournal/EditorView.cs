// Recipe editor (overlay): all fields, photo, categories. Ctrl+S saves, Esc cancels.
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Graphics.Imaging;
using Windows.Storage;
using Windows.Storage.Streams;
using Windows.System;
using Microsoft.UI.Xaml.Controls.Primitives;

namespace RecipeJournal;

public sealed class EditorView : UserControl, IOverlay
{
    readonly MainWindow _w;
    readonly Recipe _r;
    readonly TextBox _name = new() { PlaceholderText = I18n.T("Name") };
    readonly TextBox _servings = new(), _prep = new(), _cook = new(), _total = new(), _source = new(), _url = new();
    readonly ComboBox _difficulty = new() { IsEditable = true, MinWidth = 160 };
    readonly TextBox _ingredients = Multi(180), _directions = Multi(220), _notes = Multi(90), _nutrition = Multi(60);
    readonly RatingControl _rating = new() { IsClearEnabled = true };
    readonly Image _photo = new() { Stretch = Stretch.UniformToFill };
    readonly Border _photoFrame = new() { Width = 260, Height = 195, CornerRadius = new CornerRadius(12) };
    readonly StackPanel _cats = new() { Spacing = 8 };
    readonly HashSet<string> _picked;
    readonly Button _removePhoto;

    static TextBox Multi(double minHeight) => new() { AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = minHeight, IsSpellCheckEnabled = true };

    public EditorView(MainWindow w, Recipe r, bool isNew)
    {
        _w = w; _r = r;
        _photoFrame.Background = Ui.Res("ControlFillColorSecondaryBrush");
        _picked = new HashSet<string>(r.Categories);
        _removePhoto = Ui.Button(I18n.T("Entfernen"), () => { _r.PhotoData = null; _r.Photo = ""; _r.PhotoHash = ""; ShowPhoto(); }, "");

        _name.Text = r.Name; _servings.Text = r.Servings; _prep.Text = r.PrepTime; _cook.Text = r.CookTime; _total.Text = r.TotalTime;
        _source.Text = r.Source; _url.Text = r.SourceUrl;
        _ingredients.Text = r.Ingredients; _directions.Text = r.Directions; _notes.Text = r.Notes; _nutrition.Text = r.NutritionalInfo;
        foreach (var d in new[] { I18n.T("Einfach"), I18n.T("Mittel"), I18n.T("Schwer") }) _difficulty.Items.Add(d);
        _difficulty.Text = r.Difficulty;
        _rating.Value = r.Rating > 0 ? r.Rating : -1;
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(_rating, I18n.T("Bewertung"));

        var header = new Grid { Padding = new Thickness(24, 12, 24, 12), ColumnSpacing = 8 };
        header.ColumnDefinitions.Add(new ColumnDefinition());
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.Children.Add(Ui.Subtitle(isNew ? I18n.T("Neues Rezept") : I18n.T("Rezept bearbeiten")));
        var cancel = Ui.Button(I18n.T("Abbrechen"), Close, tip: "Esc");
        var save = Ui.Button(I18n.T("Sichern"), Save, "", accent: true, tip: "Ctrl+S");
        Grid.SetColumn(cancel, 1); Grid.SetColumn(save, 2);
        header.Children.Add(cancel); header.Children.Add(save);

        var form = Ui.Col(18);
        form.MaxWidth = 820;
        form.Padding = new Thickness(24, 4, 24, 40);
        form.HorizontalAlignment = HorizontalAlignment.Center;

        var top = new Grid { ColumnSpacing = 24 };
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        top.ColumnDefinitions.Add(new ColumnDefinition());
        var photoCol = Ui.Col(8, _photoFrame, Ui.Row(8, Ui.Button(I18n.T("Foto wählen"), () => _ = ChoosePhotoAsync(), ""), _removePhoto));
        top.Children.Add(photoCol);
        var basics = Ui.Col(10, Field(I18n.T("Name"), _name), Ui.Row(12, Ui.Caption(I18n.T("Bewertung")), _rating));
        Grid.SetColumn(basics, 1);
        top.Children.Add(basics);
        form.Children.Add(top);

        form.Children.Add(Ui.Card(Ui.Col(10, Ui.Text(I18n.T("Kategorien"), "BodyStrongTextBlockStyle"), _cats)));

        var times = new Grid { ColumnSpacing = 12, RowSpacing = 10 };
        for (int i = 0; i < 3; i++) times.ColumnDefinitions.Add(new ColumnDefinition());
        times.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        times.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        void Put(FrameworkElement e, int row, int col) { Grid.SetRow(e, row); Grid.SetColumn(e, col); times.Children.Add(e); }
        Put(Field(I18n.T("Portionen"), _servings), 0, 0);
        Put(Field(I18n.T("Vorbereitung"), _prep), 0, 1);
        Put(Field(I18n.T("Kochzeit"), _cook), 0, 2);
        Put(Field(I18n.T("Gesamtzeit"), _total), 1, 0);
        _difficulty.HorizontalAlignment = HorizontalAlignment.Stretch;
        Put(Field(I18n.T("Schwierigkeit"), _difficulty), 1, 1);
        form.Children.Add(times);

        form.Children.Add(Field(I18n.T("Zutaten"), _ingredients, I18n.T("Eine Zutat pro Zeile. Zeilen mit Doppelpunkt am Ende sind Überschriften, z. B. „Teig:“.")));
        form.Children.Add(Field(I18n.T("Zubereitung"), _directions, I18n.T("Ein Schritt pro Zeile. Zeiten wie „10 Min.“ werden als Timer angeboten.")));
        form.Children.Add(Field(I18n.T("Notizen"), _notes));
        form.Children.Add(Field(I18n.T("Nährwerte"), _nutrition));
        var src = new Grid { ColumnSpacing = 12 };
        src.ColumnDefinitions.Add(new ColumnDefinition());
        src.ColumnDefinitions.Add(new ColumnDefinition());
        var f1 = Field(I18n.T("Quelle"), _source); var f2 = Field(I18n.T("Adresse der Quelle"), _url);
        Grid.SetColumn(f2, 1);
        src.Children.Add(f1); src.Children.Add(f2);
        form.Children.Add(src);

        var scroll = new ScrollViewer { Content = form, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        var root = new Grid();
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition());
        root.Children.Add(header);
        Grid.SetRow(scroll, 1);
        root.Children.Add(scroll);
        Content = root;

        KeyboardAccelerators.Add(Ui.Accel(VirtualKey.S, VirtualKeyModifiers.Control, Save));
        BuildCategories();
        ShowPhoto();
        Loaded += (_, _) => _name.Focus(FocusState.Programmatic);
    }

    static FrameworkElement Field(string label, FrameworkElement input, string? hint = null)
    {
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(input, label);
        var col = Ui.Col(4, Ui.Text(label, "BodyStrongTextBlockStyle"), input);
        if (hint != null) col.Children.Add(Ui.Caption(hint));
        input.HorizontalAlignment = HorizontalAlignment.Stretch;
        return col;
    }

    void BuildCategories()
    {
        _cats.Children.Clear();
        var all = _w.Model.Categories.Select(c => c.Name).Union(_picked).Union(_w.Model.Settings.Categories)
            .Distinct().OrderBy(c => c, StringComparer.CurrentCultureIgnoreCase).ToList();
        var items = new List<UIElement>();
        foreach (var c in all)
        {
            var name = c;
            var t = new ToggleButton { Content = name, IsChecked = _picked.Contains(name), HorizontalAlignment = HorizontalAlignment.Stretch };
            t.Click += (_, _) => { if (t.IsChecked == true) _picked.Add(name); else _picked.Remove(name); };
            items.Add(t);
        }
        if (items.Count > 0)
            _cats.Children.Add(new ItemsRepeater { ItemsSource = items, Layout = new UniformGridLayout { MinItemWidth = 140, MinColumnSpacing = 6, MinRowSpacing = 6, ItemsStretch = UniformGridLayoutItemsStretch.Fill } });
        var add = new TextBox { PlaceholderText = I18n.T("Neue Kategorie"), Width = 220 };
        void Commit()
        {
            var n = add.Text.Trim();
            if (n.Length == 0) return;
            _picked.Add(n);
            BuildCategories();
        }
        add.KeyDown += (_, e) => { if (e.Key == VirtualKey.Enter) { Commit(); e.Handled = true; } };
        _cats.Children.Add(Ui.Row(8, add, Ui.Button(I18n.T("Hinzufügen"), Commit, "")));
    }

    async void ShowPhoto()
    {
        if (!string.IsNullOrEmpty(_r.PhotoData))
        {
            try { _photo.Source = await AppModel.ImageFromBase64(_r.PhotoData!, 520); }
            catch { _photo.Source = null; }
            _photoFrame.Child = _photo;
            _removePhoto.Visibility = Visibility.Visible;
        }
        else
        {
            _photo.Source = null;
            _photoFrame.Child = new FontIcon { Glyph = "", FontSize = 40, Foreground = Ui.Res("TextFillColorTertiaryBrush") };
            _removePhoto.Visibility = Visibility.Collapsed;
        }
    }

    async Task ChoosePhotoAsync()
    {
        var path = await Pickers.PickImageAsync(_w);
        if (path == null) return;
        try
        {
            _r.PhotoData = await ImageUtil.ToJpegBase64Async(path, 1600);
            ShowPhoto();
        }
        catch { _w.Say(I18n.T("Foto nicht lesbar")); }
    }

    void Save()
    {
        if (string.IsNullOrWhiteSpace(_name.Text)) { _w.Say(I18n.T("Bitte gib dem Rezept einen Namen")); _name.Focus(FocusState.Programmatic); return; }
        _r.Name = _name.Text.Trim();
        _r.Servings = _servings.Text.Trim(); _r.PrepTime = _prep.Text.Trim(); _r.CookTime = _cook.Text.Trim(); _r.TotalTime = _total.Text.Trim();
        _r.Difficulty = _difficulty.Text.Trim(); _r.Source = _source.Text.Trim(); _r.SourceUrl = _url.Text.Trim();
        _r.Ingredients = Norm(_ingredients.Text);
        _r.Directions = Norm(_directions.Text);
        _r.Notes = Norm(_notes.Text); _r.NutritionalInfo = Norm(_nutrition.Text);
        _r.Rating = _rating.Value < 0 ? 0 : (int)_rating.Value;
        _r.Categories = _picked.OrderBy(c => c, StringComparer.CurrentCultureIgnoreCase).ToList();
        if (_w.Model.Save(_r))
        {
            _w.HideOverlay();
            _w.OpenRecipe(_r.Uid);
        }
    }

    static string Norm(string s) => s.Replace("\r\n", "\n").Replace('\r', '\n').Trim();

    void Close() => _w.HideOverlay();
    public void OnEscape() => Close();
}

public static class ImageUtil
{
    /// Reads any image and returns a JPEG (max `maxSide` px on the long side) as base64.
    public static async Task<string> ToJpegBase64Async(string path, uint maxSide)
    {
        var file = await StorageFile.GetFileFromPathAsync(path);
        using var input = await file.OpenReadAsync();
        var decoder = await BitmapDecoder.CreateAsync(input);
        var scale = Math.Min(1.0, maxSide / (double)Math.Max(decoder.OrientedPixelWidth, decoder.OrientedPixelHeight));
        var transform = new BitmapTransform
        {
            ScaledWidth = Math.Max(1, (uint)(decoder.PixelWidth * scale)),
            ScaledHeight = Math.Max(1, (uint)(decoder.PixelHeight * scale)),
            InterpolationMode = BitmapInterpolationMode.Fant,
        };
        using var bitmap = await decoder.GetSoftwareBitmapAsync(BitmapPixelFormat.Bgra8, BitmapAlphaMode.Ignore, transform, ExifOrientationMode.RespectExifOrientation, ColorManagementMode.DoNotColorManage);
        using var output = new InMemoryRandomAccessStream();
        var enc = await BitmapEncoder.CreateAsync(BitmapEncoder.JpegEncoderId, output);
        enc.SetSoftwareBitmap(bitmap);
        await enc.FlushAsync();
        output.Seek(0);
        var bytes = new byte[output.Size];
        using var reader = new DataReader(output);
        await reader.LoadAsync((uint)output.Size);
        reader.ReadBytes(bytes);
        return Convert.ToBase64String(bytes);
    }
}
