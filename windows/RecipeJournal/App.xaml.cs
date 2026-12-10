// Recipe-Journal – Windows front end (WinUI 3). MIT.
using Microsoft.UI.Xaml;

namespace RecipeJournal;

public partial class App : Application
{
    public static MainWindow? Window { get; private set; }

    /// Files given on the command line (Open with … / drag onto the icon) and --screenshot <file>.
    public static List<string> Files { get; } = new();
    public static string? Screenshot { get; private set; }
    public static bool Demo { get; private set; }

    public App()
    {
        InitializeComponent();
        UnhandledException += (_, e) =>
        {
            try { File.AppendAllText(Path.Combine(Path.GetTempPath(), "recipe-journal-crash.log"), e.Exception + "\n"); } catch { }
        };
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        var argv = Environment.GetCommandLineArgs().Skip(1).ToList();
        for (int i = 0; i < argv.Count; i++)
        {
            if (argv[i] == "--screenshot") { Screenshot = i + 1 < argv.Count ? argv[++i] : "screenshot.png"; Demo = true; }
            else if (argv[i] == "--demo") Demo = true;
            else if (!argv[i].StartsWith("--") && (File.Exists(argv[i]) || Directory.Exists(argv[i]))) Files.Add(argv[i]);
        }
        Window = new MainWindow();
        if (Screenshot == null) Window.Activate();
        else Window.ShowInBackground();
    }
}
