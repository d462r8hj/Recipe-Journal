// State of the app. Data lives in the Rust core; this mirrors it for the pages.
using System.Text.Json;
using System.Text.Json.Nodes;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.Storage.Streams;

namespace RecipeJournal;

public enum RecipeFilterKind { All, Newest, TopRated, Favorites, Uncategorized, Trash, Category }

public readonly record struct RecipeFilter(RecipeFilterKind Kind, string Category = "")
{
    public string Title => Kind switch
    {
        RecipeFilterKind.All => I18n.T("Alle Rezepte"),
        RecipeFilterKind.Newest => I18n.T("Neueste"),
        RecipeFilterKind.TopRated => I18n.T("Am besten bewertet"),
        RecipeFilterKind.Favorites => I18n.T("Favoriten"),
        RecipeFilterKind.Uncategorized => I18n.T("Unkategorisiert"),
        RecipeFilterKind.Trash => I18n.T("Papierkorb"),
        _ => Category,
    };
}

public enum ViewMode { List, Compact, Grid }
public enum SortOrder { Name, Created, Rating, Time }

/// Settings of this computer (not synced); same file as the Linux app: %APPDATA%\rezeptbuch\desktop.json
public class Prefs
{
    public string? Lang { get; set; }
    public string Theme { get; set; } = "System";
    public string ViewMode { get; set; } = "List";
    public string Sort { get; set; } = "Name";

    static string PathOf() => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "rezeptbuch", "desktop.json");

    public static Prefs Load()
    {
        try { return JsonSerializer.Deserialize<Prefs>(File.ReadAllText(PathOf()), Core.Json) ?? new Prefs(); }
        catch { return new Prefs(); }
    }

    public void Save()
    {
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(PathOf())!);
            File.WriteAllText(PathOf(), JsonSerializer.Serialize(this, new JsonSerializerOptions(Core.Json) { WriteIndented = true }));
        }
        catch { }
    }
}

public sealed class CookTimer
{
    public int Id;
    public string Label = "";
    public int Total;
    public double Left;
    public bool Running = true;
    public string Clock => $"{(int)Left / 60:00}:{(int)Left % 60:00}";
}

public sealed class AppModel
{
    public static readonly AppModel Shared = new();

    public CoreStatus Status = new();
    public List<Summary> Recipes = new();
    public List<Summary> Trash = new();
    public List<CategoryCount> Categories = new();
    public List<GroceryList> Groceries = new();
    public List<PantryItem> Pantry = new();
    public List<Meal> Meals = new();
    public List<RecipeMenu> Menus = new();
    public CookbookSettings Settings = new();
    public Prefs Prefs = Prefs.Load();

    public RecipeFilter Filter = new(RecipeFilterKind.All);
    public string Search = "";
    HashSet<string>? _hits;
    public SortOrder Sort = SortOrder.Name;
    public ViewMode View = ViewMode.List;
    public string? SelectedList;
    public string? SelectedMenu;

    public readonly List<CookTimer> Timers = new();
    int _nextTimer = 1;

    /// Raised after data changed (pages reload their view).
    public event Action? DataChanged;
    public event Action<string>? Toast;
    public event Action<string>? TimerFinished;

    public AppModel()
    {
        Sort = Enum.TryParse<SortOrder>(Prefs.Sort, out var s) ? s : SortOrder.Name;
        View = Enum.TryParse<ViewMode>(Prefs.ViewMode, out var v) ? v : ViewMode.List;
        I18n.Use(Environment.GetEnvironmentVariable("RECIPE_JOURNAL_LANG") ?? Prefs.Lang);
    }

    public void Say(string text) => Toast?.Invoke(text);
    public void SayError(Exception e) => Toast?.Invoke(e.Message);
    public void Changed() => DataChanged?.Invoke();

    // ---------- loading ----------

    public void Start(bool demo)
    {
        try { Status = Core.Get<CoreStatus>(new { cmd = demo ? "open_demo" : "open_saved" }); }
        catch (Exception e) { SayError(e); }
        ReloadAll();
    }

    public void ReloadAll()
    {
        if (!Status.Open) { Changed(); return; }
        ReloadRecipes(notify: false);
        ReloadDocs();
        Changed();
    }

    public void ReloadRecipes(bool notify = true)
    {
        try
        {
            Recipes = Core.List<Summary>(new { cmd = "recipes" });
            Trash = Core.List<Summary>(new { cmd = "trash_list" });
            Categories = Core.List<CategoryCount>(new { cmd = "categories" });
            Status = Core.Get<CoreStatus>(new { cmd = "status" });
        }
        catch (Exception e) { SayError(e); }
        UpdateSearch();
        if (notify) Changed();
    }

    public void ReloadDocs()
    {
        try
        {
            Groceries = Doc<List<GroceryList>>("groceries") ?? new();
            Pantry = Doc<List<PantryItem>>("pantry") ?? new();
            Meals = Doc<List<Meal>>("meals") ?? new();
            Menus = Doc<List<RecipeMenu>>("menus") ?? new();
            Settings = Doc<CookbookSettings>("settings") ?? new();
        }
        catch (Exception e) { SayError(e); }
        if (SelectedList == null || Groceries.All(g => g.Id != SelectedList)) SelectedList = Groceries.FirstOrDefault()?.Id;
        SelectedMenu ??= Menus.FirstOrDefault()?.Id;
    }

    T? Doc<T>(string name) => Core.Call(new { cmd = "doc_get", name }) is { } n ? n.Deserialize<T>(Core.Json) : default;

    public void SaveDoc(string name)
    {
        object value = name switch
        {
            "groceries" => Groceries,
            "pantry" => Pantry,
            "meals" => Meals,
            "menus" => Menus,
            _ => Settings,
        };
        try { Core.Call(new JsonObject { ["cmd"] = "doc_set", ["name"] = name, ["value"] = JsonSerializer.SerializeToNode(value, value.GetType(), Core.Json) }); }
        catch (Exception e) { SayError(e); }
    }

    /// Another device changed the synced folder -> reload. Returns true when something changed.
    public bool Poll()
    {
        if (!Status.Open) return false;
        try
        {
            if (Core.Call(new { cmd = "poll" })?.GetValue<bool>() == true)
            {
                _photos.Clear();
                ReloadAll();
                return true;
            }
        }
        catch { }
        return false;
    }

    // ---------- cookbooks ----------

    public void OpenCookbook(string path, bool copy = false)
    {
        try
        {
            Status = Core.Get<CoreStatus>(new { cmd = "open", dir = path, copy });
            _photos.Clear();
            Filter = new(RecipeFilterKind.All);
            ReloadAll();
            Say(I18n.Tf("Kochbuch „%@“ geöffnet", Status.Folder ?? ""));
        }
        catch (Exception e) { SayError(e); }
    }

    public void TryWithSamples()
    {
        try { Status = Core.Get<CoreStatus>(new { cmd = "open_demo" }); }
        catch (Exception e) { SayError(e); }
        ReloadAll();
    }

    public void ForgetCookbook(string path)
    {
        try { Status = Core.Get<CoreStatus>(new { cmd = "forget_cookbook", dir = path }); }
        catch (Exception e) { SayError(e); }
        Changed();
    }

    public string CookbookName => Status.Demo == true ? I18n.T("Mein Kochbuch") : Status.Folder ?? I18n.T("Mein Kochbuch");

    // ---------- recipes ----------

    public List<Summary> VisibleRecipes()
    {
        IEnumerable<Summary> list = Filter.Kind switch
        {
            RecipeFilterKind.All => Recipes,
            RecipeFilterKind.Newest => Recipes.OrderByDescending(r => r.Created).Take(50),
            RecipeFilterKind.TopRated => Recipes.Where(r => r.Rating >= 4),
            RecipeFilterKind.Favorites => Recipes.Where(r => r.OnFavorites),
            RecipeFilterKind.Uncategorized => Recipes.Where(r => r.Categories.Count == 0),
            RecipeFilterKind.Trash => Trash,
            _ => Recipes.Where(r => r.Categories.Contains(Filter.Category)),
        };
        if (_hits != null) list = list.Where(r => _hits.Contains(r.Uid));
        if (Filter.Kind == RecipeFilterKind.Newest) return list.ToList();
        if (Filter.Kind == RecipeFilterKind.TopRated)
            return list.OrderByDescending(r => r.Rating).ThenBy(r => r.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
        return Sort switch
        {
            SortOrder.Created => list.OrderByDescending(r => r.Created).ToList(),
            SortOrder.Rating => list.OrderByDescending(r => r.Rating).ThenBy(r => r.Name, StringComparer.CurrentCultureIgnoreCase).ToList(),
            SortOrder.Time => list.OrderBy(r => Minutes(r.TotalTime)).ToList(),
            _ => list.OrderBy(r => r.Name, StringComparer.CurrentCultureIgnoreCase).ToList(),
        };
    }

    static int Minutes(string s)
    {
        var nums = System.Text.RegularExpressions.Regex.Matches(s, @"\d+").Select(m => int.Parse(m.Value)).ToList();
        if (nums.Count == 0) return int.MaxValue;
        if (s.Contains("std", StringComparison.OrdinalIgnoreCase) || s.Contains('h', StringComparison.OrdinalIgnoreCase))
            return nums[0] * 60 + (nums.Count > 1 ? nums[1] : 0);
        return nums[0];
    }

    public void UpdateSearch()
    {
        var q = Search.Trim();
        if (q.Length == 0) { _hits = null; return; }
        try { _hits = Core.List<string>(new { cmd = "search", query = q }).ToHashSet(); }
        catch { _hits = null; }
    }

    public Summary? SummaryOf(string uid) => Recipes.FirstOrDefault(r => r.Uid == uid) ?? Trash.FirstOrDefault(r => r.Uid == uid);
    public bool InTrash(string uid) => Trash.Any(r => r.Uid == uid);

    public Recipe? RecipeOf(string uid)
    {
        try { return Core.Get<Recipe>(new { cmd = "recipe", uid }); }
        catch { return null; }
    }

    public void Update(string uid, Dictionary<string, object?> fields)
    {
        var f = new JsonObject { ["uid"] = uid };
        foreach (var (k, v) in fields) f[k] = v is null ? null : JsonSerializer.SerializeToNode(v, v.GetType(), Core.Json);
        try { Core.Call(new JsonObject { ["cmd"] = "update", ["fields"] = f }); ReloadRecipes(); }
        catch (Exception e) { SayError(e); }
    }

    public bool Save(Recipe r)
    {
        try
        {
            Core.Call(new JsonObject { ["cmd"] = "update", ["fields"] = Core.ToNode(r) });
            ReloadRecipes();
            Say(I18n.Tf("„%@“ gespeichert", r.Name));
            return true;
        }
        catch (Exception e) { SayError(e); return false; }
    }

    public Recipe NewRecipe()
    {
        var r = new Recipe { Created = DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss") };
        if (Filter.Kind == RecipeFilterKind.Category) r.Categories = new() { Filter.Category };
        return r;
    }

    public Recipe? RecipeForEditing(string uid)
    {
        var r = RecipeOf(uid);
        if (r == null) return null;
        try { r.PhotoData = Core.Call(new { cmd = "photo", uid })?.GetValue<string>(); } catch { }
        return r;
    }

    public void MoveToTrash(string uid)
    {
        var name = SummaryOf(uid)?.Name ?? I18n.T("Rezept");
        try { Core.Call(new { cmd = "trash", uid }); } catch (Exception e) { SayError(e); }
        Settings.Pinned.Remove(uid);
        SaveDoc("settings");
        ReloadRecipes();
        Say(I18n.Tf("„%@“ in den Papierkorb gelegt", name));
    }

    public void Restore(string uid)
    {
        try { Core.Call(new { cmd = "restore", uid }); } catch (Exception e) { SayError(e); }
        ReloadRecipes();
        Say(I18n.T("Wiederhergestellt"));
    }

    public void Purge(string? uid)
    {
        try { Core.Call(uid == null ? new JsonObject { ["cmd"] = "purge" } : new JsonObject { ["cmd"] = "purge", ["uid"] = uid }); }
        catch (Exception e) { SayError(e); }
        ReloadRecipes();
    }

    public void TogglePin(string uid)
    {
        if (!Settings.Pinned.Remove(uid)) Settings.Pinned.Add(uid);
        SaveDoc("settings");
        Changed();
    }

    public void AddCategory(string name)
    {
        var n = name.Trim();
        if (n.Length == 0 || Settings.Categories.Contains(n)) return;
        Settings.Categories.Add(n);
        SaveDoc("settings");
        ReloadRecipes();
    }

    // ---------- photos ----------

    readonly Dictionary<string, BitmapImage> _photos = new();

    /// Decoded photo (cached by the content key); decode width keeps thumbnails small.
    public async Task<BitmapImage?> PhotoAsync(Summary s, int decodeWidth = 0)
    {
        if (!s.HasPhoto) return null;
        var key = s.PhotoKey + "@" + decodeWidth;
        if (_photos.TryGetValue(key, out var cached)) return cached;
        try
        {
            var b64 = Core.Call(new { cmd = "photo", uid = s.Uid })?.GetValue<string>();
            if (string.IsNullOrEmpty(b64)) return null;
            return _photos[key] = await ImageFromBase64(b64, decodeWidth);
        }
        catch { return null; }
    }

    public static async Task<BitmapImage> ImageFromBase64(string b64, int decodeWidth = 0)
    {
        var bytes = Convert.FromBase64String(b64);
        using var stream = new InMemoryRandomAccessStream();
        using (var writer = new DataWriter(stream.GetOutputStreamAt(0)))
        {
            writer.WriteBytes(bytes);
            await writer.StoreAsync();
            writer.DetachStream();
        }
        stream.Seek(0);
        var img = new BitmapImage();
        if (decodeWidth > 0) img.DecodePixelWidth = decodeWidth;
        await img.SetSourceAsync(stream);
        return img;
    }

    // ---------- import / export ----------

    public async Task<ImportReport?> ImportAsync(IEnumerable<string> paths)
    {
        var list = paths.ToList();
        if (list.Count == 0) return null;
        try
        {
            var report = await Task.Run(() => Core.Get<ImportReport>(new { cmd = "import", paths = list }));
            ReloadRecipes();
            var msg = I18n.Tf("%lld neu, %lld aktualisiert aus %lld Dateien", report.Added, report.Updated, report.Files);
            if (report.Errors.Count > 0) msg += " · " + I18n.Tf("%lld Hinweise", report.Errors.Count);
            Say(msg);
            return report;
        }
        catch (Exception e) { SayError(e); return null; }
    }

    public string ExportExt(string format, int count)
    {
        try { return Core.Str(new { cmd = "export_ext", format, count }); } catch { return "json"; }
    }

    public bool Export(IEnumerable<string> uids, string path, string format)
    {
        try { Core.Call(new { cmd = "export", uids = uids.ToList(), path, format }); Say(I18n.T("Exportiert")); return true; }
        catch (Exception e) { SayError(e); return false; }
    }

    public async Task SetStorageFormatAsync(string id, bool convert)
    {
        try
        {
            var result = await Task.Run(() => Core.Call(new { cmd = "set_format", format = id, convert }));
            var n = result?["converted"]?.GetValue<int>() ?? 0;
            _photos.Clear();
            ReloadAll();
            Say(convert ? I18n.Tf("%lld Rezepte umgewandelt", n) : I18n.T("Speicherformat geändert"));
        }
        catch (Exception e) { SayError(e); }
    }

    // ---------- shopping, pantry, helpers ----------

    public void AddToGroceries(IEnumerable<string> uids, double factor = 1)
    {
        var list = SelectedList ?? Groceries.FirstOrDefault()?.Id ?? "";
        try
        {
            var n = Core.Call(new { cmd = "grocery_add_recipes", list_id = list, uids = uids.ToList(), factor })?.GetValue<int>() ?? 0;
            ReloadDocs();
            Changed();
            Say(I18n.Tf("%lld Zutaten auf die Einkaufsliste gesetzt", n));
        }
        catch (Exception e) { SayError(e); }
    }

    public string AisleFor(string name)
    {
        try { return Core.Str(new { cmd = "aisle", name }); } catch { return I18n.T("Sonstiges"); }
    }

    public List<string> Aisles()
    {
        try { return Core.List<string>(new { cmd = "aisles" }); } catch { return new(); }
    }

    public List<TimerHint> TimerHints(string text)
    {
        try { return Core.List<TimerHint>(new { cmd = "timers", text }); } catch { return new(); }
    }

    public List<Step> Steps(string text)
    {
        try { return Core.List<Step>(new { cmd = "steps", text }); } catch { return new(); }
    }

    public string Scaled(string text, double factor)
    {
        if (factor == 1) return text;
        try { return Core.Str(new { cmd = "scale_text", text, factor }); } catch { return text; }
    }

    public (string Qty, string Name) Quantity(string line)
    {
        try
        {
            var v = Core.List<string>(new { cmd = "split_quantity", line });
            return v.Count >= 2 ? (v[0], v[1]) : ("", line);
        }
        catch { return ("", line); }
    }

    // ---------- timers ----------

    public CookTimer StartTimer(string label, int seconds)
    {
        var t = new CookTimer { Id = _nextTimer++, Label = label, Total = seconds, Left = seconds };
        Timers.Add(t);
        Changed();
        return t;
    }

    public void ToggleTimer(int id) { var t = Timers.FirstOrDefault(x => x.Id == id); if (t != null) t.Running = !t.Running; }
    public void RemoveTimer(int id) { Timers.RemoveAll(t => t.Id == id); Changed(); }

    /// Called every second by the window.
    public bool Tick()
    {
        bool any = false;
        foreach (var t in Timers.ToList())
        {
            if (!t.Running) continue;
            any = true;
            t.Left -= 1;
            if (t.Left <= 0)
            {
                t.Left = 0;
                t.Running = false;
                TimerFinished?.Invoke(t.Label);
            }
        }
        return any;
    }
}
