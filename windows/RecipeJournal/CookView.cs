// Cooking mode (overlay): one large step at a time, ingredients to tick off, timers.
// Right/Space/PageDown: next step · Left/PageUp: previous · Esc: leave.
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Windows.System;

namespace RecipeJournal;

public sealed class CookView : UserControl, IOverlay
{
    readonly MainWindow _w;
    readonly Recipe _r;
    readonly double _factor;
    readonly List<(string Heading, Step Step)> _steps = new();
    readonly TextBlock _counter = Ui.Caption("");
    readonly TextBlock _heading = new() { Style = Ui.Sty("BodyStrongTextBlockStyle") };
    readonly TextBlock _text = new() { FontSize = 28, TextWrapping = TextWrapping.Wrap, LineHeight = 40 };
    readonly StackPanel _hints = new() { Orientation = Orientation.Horizontal, Spacing = 8 };
    readonly Button _prev, _next;
    readonly TimerBar _timers;
    int _index;

    AppModel M => _w.Model;

    public CookView(MainWindow w, string uid, double factor)
    {
        _w = w; _factor = factor;
        _r = M.RecipeOf(uid) ?? new Recipe();
        _timers = new TimerBar(w);
        string heading = "";
        foreach (var s in M.Steps(_r.Directions))
        {
            if (s.Heading) { heading = s.Text.TrimEnd(':'); continue; }
            _steps.Add((heading, s));
        }

        var header = new Grid { Padding = new Thickness(24, 12, 24, 12), ColumnSpacing = 12 };
        header.ColumnDefinitions.Add(new ColumnDefinition());
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        header.Children.Add(Ui.Col(0, Ui.Subtitle(_r.Name), _counter));
        var timer = Ui.Button(I18n.T("Neuer Timer"), () => _ = NewTimerAsync(), "");
        var close = Ui.Button(I18n.T("Kochmodus beenden"), OnEscape, "", tip: "Esc");
        Grid.SetColumn(timer, 1); Grid.SetColumn(close, 2);
        header.Children.Add(timer); header.Children.Add(close);

        // ingredients
        var ing = Ui.Col(4, Ui.Subtitle(I18n.T("Zutaten")));
        foreach (var raw in M.Scaled(_r.Ingredients, factor).Replace("\r", "").Split('\n'))
        {
            var line = raw.Trim();
            if (line.Length == 0) continue;
            if (line.EndsWith(':') && line.Length < 48) { ing.Children.Add(new TextBlock { Text = line.TrimEnd(':'), FontWeight = FontWeights.SemiBold, Foreground = Ui.Res("AccentTextFillColorPrimaryBrush"), Margin = new Thickness(0, 8, 0, 0) }); continue; }
            var tb = new TextBlock { Text = line, TextWrapping = TextWrapping.Wrap };
            var cb = new CheckBox { Content = tb, MinWidth = 0 };
            cb.Checked += (_, _) => tb.Opacity = 0.5;
            cb.Unchecked += (_, _) => tb.Opacity = 1;
            ing.Children.Add(cb);
        }
        var ingCard = Ui.Card(new ScrollViewer { Content = ing }, 16);
        ingCard.Width = 340;
        ingCard.Margin = new Thickness(24, 0, 0, 24);

        _prev = Ui.Button(I18n.T("Zurück"), () => Go(-1), "", tip: "←");
        _next = Ui.Button(I18n.T("Weiter"), () => Go(1), "", accent: true, tip: "→ / Space");
        var stepPanel = Ui.Col(18, _heading, _text, _hints);
        var nav = Ui.Row(12, _prev, _next);
        var main = new Grid { Padding = new Thickness(40, 8, 40, 24), RowSpacing = 16 };
        main.RowDefinitions.Add(new RowDefinition());
        main.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        main.Children.Add(new ScrollViewer { Content = stepPanel, VerticalAlignment = VerticalAlignment.Center });
        Grid.SetRow(nav, 1);
        main.Children.Add(nav);

        var body = new Grid();
        body.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        body.ColumnDefinitions.Add(new ColumnDefinition());
        body.Children.Add(ingCard);
        Grid.SetColumn(main, 1);
        body.Children.Add(main);

        var root = new Grid();
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.RowDefinitions.Add(new RowDefinition());
        root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        root.Children.Add(header);
        Grid.SetRow(body, 1);
        root.Children.Add(body);
        Grid.SetRow(_timers, 2);
        root.Children.Add(_timers);
        Content = root;

        foreach (var k in new[] { VirtualKey.Right, VirtualKey.Space, VirtualKey.PageDown, VirtualKey.Down }) KeyboardAccelerators.Add(Ui.Accel(k, VirtualKeyModifiers.None, () => Go(1)));
        foreach (var k in new[] { VirtualKey.Left, VirtualKey.PageUp, VirtualKey.Up }) KeyboardAccelerators.Add(Ui.Accel(k, VirtualKeyModifiers.None, () => Go(-1)));
        KeyboardAcceleratorPlacementMode = Microsoft.UI.Xaml.Input.KeyboardAcceleratorPlacementMode.Hidden;
        M.DataChanged += OnData;
        Unloaded += (_, _) => M.DataChanged -= OnData;
        Loaded += (_, _) => _next.Focus(FocusState.Programmatic);
        Show();
    }

    void OnData() => DispatcherQueue.TryEnqueue(() => _timers.Refresh());

    void Go(int delta)
    {
        if (_steps.Count == 0) return;
        _index = Math.Clamp(_index + delta, 0, _steps.Count - 1);
        Show();
    }

    void Show()
    {
        _timers.Refresh();
        if (_steps.Count == 0)
        {
            _text.Text = I18n.T("Keine Zubereitung eingetragen");
            _counter.Text = "";
            _prev.IsEnabled = _next.IsEnabled = false;
            return;
        }
        var (heading, step) = _steps[_index];
        _counter.Text = I18n.Tf("Schritt %lld von %lld", _index + 1, _steps.Count);
        _heading.Text = heading;
        _heading.Visibility = heading.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
        _text.Text = step.Text;
        _hints.Children.Clear();
        foreach (var h in M.TimerHints(step.Text))
        {
            var hint = h;
            _hints.Children.Add(Ui.Button($"{hint.Label}", () => { M.StartTimer($"{_r.Name}: {hint.Label}", hint.Seconds); _timers.Refresh(); }, "", tip: I18n.T("Timer starten")));
        }
        _prev.IsEnabled = _index > 0;
        _next.IsEnabled = _index < _steps.Count - 1;
    }

    async Task NewTimerAsync()
    {
        var minutes = new NumberBox { Header = I18n.T("Minuten"), Value = 10, Minimum = 1, Maximum = 600, SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Inline };
        var label = new TextBox { Header = I18n.T("Name"), Text = _r.Name };
        var d = new ContentDialog
        {
            XamlRoot = XamlRoot, Title = I18n.T("Neuer Timer"), Content = Ui.Col(12, label, minutes),
            PrimaryButtonText = I18n.T("Starten"), CloseButtonText = I18n.T("Abbrechen"), DefaultButton = ContentDialogButton.Primary,
        };
        if (await d.ShowAsync() == ContentDialogResult.Primary && !double.IsNaN(minutes.Value))
        {
            M.StartTimer(label.Text, (int)(minutes.Value * 60));
            _timers.Refresh();
        }
    }

    public void OnEscape() => _w.HideOverlay();
}
