// English / German texts. German texts are the keys (like the Apple apps and the Linux app).
// Translations: the shared String Catalog + Strings\desktop.json (texts of the desktop apps)
// + Strings\windows.json (texts only this app shows).
using System.Globalization;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace RecipeJournal;

public static class I18n
{
    sealed record Entry(string? One, string Other);

    static readonly Dictionary<string, Entry> En = new();
    static readonly Dictionary<string, Entry> De = new();
    static bool _loaded;

    public static bool English { get; private set; }

    /// null = like the system, "de" or "en"
    public static void Use(string? choice)
    {
        Load();
        English = choice switch
        {
            "en" => true,
            "de" => false,
            _ => !CultureInfo.CurrentUICulture.TwoLetterISOLanguageName.Equals("de", StringComparison.OrdinalIgnoreCase),
        };
    }

    static void Load()
    {
        if (_loaded) return;
        _loaded = true;
        var dir = Path.Combine(AppContext.BaseDirectory, "Strings");
        try
        {
            using var doc = JsonDocument.Parse(File.ReadAllBytes(Path.Combine(dir, "Localizable.xcstrings")));
            foreach (var s in doc.RootElement.GetProperty("strings").EnumerateObject())
            {
                if (!s.Value.TryGetProperty("localizations", out var loc)) continue;
                Read(loc, "en", s.Name, En);
                Read(loc, "de", s.Name, De);
            }
        }
        catch { /* texts stay German */ }
        foreach (var file in new[] { "desktop.json", "windows.json" })
        {
            try
            {
                var map = JsonSerializer.Deserialize<Dictionary<string, string>>(File.ReadAllText(Path.Combine(dir, file)));
                if (map != null) foreach (var (de, en) in map) En[de] = new Entry(null, en);
            }
            catch { }
        }
    }

    static void Read(JsonElement loc, string lang, string key, Dictionary<string, Entry> into)
    {
        if (!loc.TryGetProperty(lang, out var l)) return;
        if (l.TryGetProperty("stringUnit", out var u))
        {
            into[key] = new Entry(null, u.GetProperty("value").GetString() ?? key);
        }
        else if (l.TryGetProperty("variations", out var v) && v.TryGetProperty("plural", out var p))
        {
            string? one = p.TryGetProperty("one", out var o) ? o.GetProperty("stringUnit").GetProperty("value").GetString() : null;
            string other = p.TryGetProperty("other", out var x) ? x.GetProperty("stringUnit").GetProperty("value").GetString() ?? key : key;
            into[key] = new Entry(one, other);
        }
    }

    /// Translate a German text.
    public static string T(string de)
    {
        Load();
        var table = English ? En : De;
        return table.TryGetValue(de, out var e) ? e.Other : de;
    }

    static readonly Regex Placeholder = new(@"%(\d+\$)?(@|lld|d|ld|f|\.\d+f)");

    /// Translate and fill %@ / %lld placeholders in order; picks the singular when the first number is 1.
    public static string Tf(string de, params object[] args)
    {
        Load();
        var table = English ? En : De;
        string text = de;
        if (table.TryGetValue(de, out var e))
        {
            text = e.Other;
            if (e.One != null && args.Length > 0 && args[0] is int n && n == 1) text = e.One;
        }
        int i = 0;
        return Placeholder.Replace(text, m =>
        {
            int index = m.Groups[1].Success ? int.Parse(m.Groups[1].Value.TrimEnd('$')) - 1 : i++;
            return index < args.Length ? Convert.ToString(args[index], CultureInfo.CurrentCulture) ?? "" : "";
        });
    }
}
