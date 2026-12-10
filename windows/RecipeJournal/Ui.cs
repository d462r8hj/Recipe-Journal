// Small helpers to build WinUI controls in code, using Windows 11 theme resources.
using Microsoft.UI;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.System;
using Windows.UI;

namespace RecipeJournal;

public static class Ui
{
    public static Brush Res(string key) => (Brush)Application.Current.Resources[key];
    public static Style Sty(string key) => (Style)Application.Current.Resources[key];

    public static TextBlock Text(string text, string style = "BodyTextBlockStyle", bool secondary = false, bool wrap = true)
    {
        var t = new TextBlock { Text = text, Style = Sty(style), TextWrapping = wrap ? TextWrapping.Wrap : TextWrapping.NoWrap };
        if (secondary) t.Foreground = Res("TextFillColorSecondaryBrush");
        return t;
    }

    public static TextBlock Title(string text) => Text(text, "TitleTextBlockStyle");
    public static TextBlock Subtitle(string text) => Text(text, "SubtitleTextBlockStyle");
    public static TextBlock Caption(string text) => Text(text, "CaptionTextBlockStyle", secondary: true);

    public static FontIcon Icon(string glyph, double size = 16) => new() { Glyph = glyph, FontSize = size };

    public static Button Button(string label, Action onClick, string? glyph = null, bool accent = false, string? tip = null)
    {
        var b = new Button();
        if (accent) b.Style = Sty("AccentButtonStyle");
        b.Content = glyph == null ? label : Row(6, Icon(glyph, 14), new TextBlock { Text = label, VerticalAlignment = VerticalAlignment.Center });
        b.Click += (_, _) => onClick();
        if (tip != null) ToolTipService.SetToolTip(b, tip);
        return b;
    }

    public static Button IconButton(string glyph, string tip, Action onClick)
    {
        var b = new Button { Content = Icon(glyph, 14), Padding = new Thickness(8), Background = new SolidColorBrush(Colors.Transparent), BorderThickness = new Thickness(0) };
        ToolTipService.SetToolTip(b, tip);
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(b, tip);
        b.Click += (_, _) => onClick();
        return b;
    }

    public static StackPanel Row(double spacing, params UIElement[] children)
    {
        var p = new StackPanel { Orientation = Orientation.Horizontal, Spacing = spacing };
        foreach (var c in children) p.Children.Add(c);
        return p;
    }

    public static StackPanel Col(double spacing, params UIElement[] children)
    {
        var p = new StackPanel { Spacing = spacing };
        foreach (var c in children) p.Children.Add(c);
        return p;
    }

    /// Rounded card like the Windows 11 settings pages.
    public static Border Card(UIElement content, double padding = 16) => new()
    {
        Background = Res("CardBackgroundFillColorDefaultBrush"),
        BorderBrush = Res("CardStrokeColorDefaultBrush"),
        BorderThickness = new Thickness(1),
        CornerRadius = new CornerRadius(8),
        Padding = new Thickness(padding),
        Child = content,
    };

    public static Border Pill(string text, bool accent = false)
    {
        var t = new TextBlock { Text = text, Style = Sty("CaptionTextBlockStyle") };
        if (accent) t.Foreground = Res("TextOnAccentFillColorPrimaryBrush");
        return new Border
        {
            Background = accent ? Res("AccentFillColorDefaultBrush") : Res("ControlFillColorSecondaryBrush"),
            CornerRadius = new CornerRadius(10),
            Padding = new Thickness(10, 3, 10, 3),
            Child = t,
        };
    }

    public static MenuFlyoutItem Item(string text, Action onClick, string? glyph = null, VirtualKey? key = null, VirtualKeyModifiers mod = VirtualKeyModifiers.None)
    {
        var i = new MenuFlyoutItem { Text = text };
        if (glyph != null) i.Icon = Icon(glyph);
        if (key != null) i.KeyboardAccelerators.Add(new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = key.Value, Modifiers = mod });
        i.Click += (_, _) => onClick();
        return i;
    }

    public static Microsoft.UI.Xaml.Input.KeyboardAccelerator Accel(VirtualKey key, VirtualKeyModifiers mod = VirtualKeyModifiers.None, Action? onInvoked = null)
    {
        var a = new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = key, Modifiers = mod };
        if (onInvoked != null) a.Invoked += (_, e) => { e.Handled = true; onInvoked(); };
        return a;
    }

    public static async Task<ContentDialogResult> Ask(XamlRoot root, string title, string message, string primary, string? close = null)
    {
        var d = new ContentDialog
        {
            XamlRoot = root,
            Title = title,
            Content = new TextBlock { Text = message, TextWrapping = TextWrapping.Wrap },
            PrimaryButtonText = primary,
            CloseButtonText = close ?? I18n.T("Abbrechen"),
            DefaultButton = ContentDialogButton.Primary,
        };
        return await d.ShowAsync();
    }

    public static async Task<string?> Prompt(XamlRoot root, string title, string placeholder, string primary, string initial = "", bool multiline = false, string? message = null)
    {
        var box = new TextBox { PlaceholderText = placeholder, Text = initial, AcceptsReturn = multiline, TextWrapping = multiline ? TextWrapping.Wrap : TextWrapping.NoWrap, MinHeight = multiline ? 160 : 0 };
        var content = Col(10);
        if (message != null) content.Children.Add(new TextBlock { Text = message, TextWrapping = TextWrapping.Wrap });
        content.Children.Add(box);
        var d = new ContentDialog
        {
            XamlRoot = root,
            Title = title,
            Content = content,
            PrimaryButtonText = primary,
            CloseButtonText = I18n.T("Abbrechen"),
            DefaultButton = ContentDialogButton.Primary,
        };
        d.Opened += (_, _) => box.Focus(FocusState.Programmatic);
        return await d.ShowAsync() == ContentDialogResult.Primary ? box.Text : null;
    }

    /// Placeholder for empty pages.
    public static UIElement Empty(string glyph, string title, string text) => new StackPanel
    {
        HorizontalAlignment = HorizontalAlignment.Center,
        VerticalAlignment = VerticalAlignment.Center,
        Spacing = 8,
        MaxWidth = 420,
        Children =
        {
            new FontIcon { Glyph = glyph, FontSize = 40, Foreground = Res("TextFillColorTertiaryBrush"), HorizontalAlignment = HorizontalAlignment.Center },
            new TextBlock { Text = title, Style = Sty("SubtitleTextBlockStyle"), HorizontalAlignment = HorizontalAlignment.Center, TextAlignment = TextAlignment.Center },
            new TextBlock { Text = text, Style = Sty("BodyTextBlockStyle"), Foreground = Res("TextFillColorSecondaryBrush"), TextAlignment = TextAlignment.Center, TextWrapping = TextWrapping.Wrap },
        },
    };

    /// Recipe-coloured placeholder with the first letter (like the other platforms).
    public static Border Letter(string name, double size, double radius = 8)
    {
        var palette = new[] { "#A8896A", "#7FA06A", "#D9694A", "#E0A24A", "#6A8FB0", "#9A74A8", "#6AA89A" };
        var hash = 0;
        foreach (var ch in name) hash = (hash * 31 + ch) & 0x7fffffff;
        var c = ParseColor(palette[hash % palette.Length]);
        var first = string.IsNullOrWhiteSpace(name) ? "?" : name.Trim()[..1].ToUpperInvariant();
        return new Border
        {
            Width = size,
            Height = size,
            CornerRadius = new CornerRadius(radius),
            Background = new SolidColorBrush(c),
            Child = new TextBlock { Text = first, FontSize = size * 0.45, Foreground = new SolidColorBrush(Colors.White), HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center, FontWeight = FontWeights.SemiBold },
        };
    }

    public static Color ParseColor(string hex)
    {
        hex = hex.TrimStart('#');
        return Color.FromArgb(255, Convert.ToByte(hex[..2], 16), Convert.ToByte(hex[2..4], 16), Convert.ToByte(hex[4..6], 16));
    }
}
