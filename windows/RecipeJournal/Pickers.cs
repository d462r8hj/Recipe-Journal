// File and folder pickers for an unpackaged WinUI 3 app (they need the window handle).
using Windows.Storage;
using Windows.Storage.Pickers;

namespace RecipeJournal;

public static class Pickers
{
    public static async Task<string?> PickFolderAsync(MainWindow w, string title)
    {
        var p = new FolderPicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary };
        p.FileTypeFilter.Add("*");
        WinRT.Interop.InitializeWithWindow.Initialize(p, w.Hwnd);
        var f = await p.PickSingleFolderAsync();
        return f?.Path;
    }

    public static async Task<List<string>> PickFilesAsync(MainWindow w, IEnumerable<string> extensions)
    {
        var p = new FileOpenPicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary };
        foreach (var e in extensions) p.FileTypeFilter.Add(e);
        p.FileTypeFilter.Add("*");
        WinRT.Interop.InitializeWithWindow.Initialize(p, w.Hwnd);
        var files = await p.PickMultipleFilesAsync();
        return files?.Select(f => f.Path).ToList() ?? new List<string>();
    }

    public static async Task<string?> PickImageAsync(MainWindow w)
    {
        var p = new FileOpenPicker { SuggestedStartLocation = PickerLocationId.PicturesLibrary };
        foreach (var e in new[] { ".jpg", ".jpeg", ".png", ".webp", ".bmp", ".gif" }) p.FileTypeFilter.Add(e);
        WinRT.Interop.InitializeWithWindow.Initialize(p, w.Hwnd);
        var f = await p.PickSingleFileAsync();
        return f?.Path;
    }

    public static async Task<string?> SaveFileAsync(MainWindow w, string suggestedName, string extension, string description)
    {
        var p = new FileSavePicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary, SuggestedFileName = suggestedName };
        p.FileTypeChoices.Add(description, new List<string> { "." + extension.TrimStart('.') });
        WinRT.Interop.InitializeWithWindow.Initialize(p, w.Hwnd);
        var f = await p.PickSaveFileAsync();
        return f?.Path;
    }
}
