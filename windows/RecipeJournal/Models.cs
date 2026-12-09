// Models that mirror the core's JSON (see apple/Sources/Rezeptbuch/Core.swift).
using System.Text.Json.Serialization;

namespace RecipeJournal;

public class CookbookRef
{
    public string Path { get; set; } = "";
    public string Name { get; set; } = "";
    public string Service { get; set; } = "";
}

public class CoreStatus
{
    public bool Open { get; set; }
    public List<CookbookRef> Cookbooks { get; set; } = new();
    public string? SavedDir { get; set; }
    public string? Dir { get; set; }
    public bool? Demo { get; set; }
    public string? Service { get; set; }
    public string? Folder { get; set; }
    public int? Count { get; set; }
    public List<string>? Errors { get; set; }
    public string? Format { get; set; }
    public int? ForeignCount { get; set; }
}

public class Summary
{
    public string Uid { get; set; } = "";
    public string Name { get; set; } = "";
    public List<string> Categories { get; set; } = new();
    public int Rating { get; set; }
    public bool OnFavorites { get; set; }
    public string Created { get; set; } = "";
    public bool HasPhoto { get; set; }
    public string PhotoKey { get; set; } = "";
    public string Servings { get; set; } = "";
    public string PrepTime { get; set; } = "";
    public string CookTime { get; set; } = "";
    public string TotalTime { get; set; } = "";
    public string Difficulty { get; set; } = "";
    public string Source { get; set; } = "";
    public string Hash { get; set; } = "";
}

public class Recipe
{
    public string Uid { get; set; } = Guid.NewGuid().ToString().ToUpperInvariant();
    public string Name { get; set; } = "";
    public string Ingredients { get; set; } = "";
    public string Directions { get; set; } = "";
    public string Notes { get; set; } = "";
    public string Servings { get; set; } = "";
    public string PrepTime { get; set; } = "";
    public string CookTime { get; set; } = "";
    public string TotalTime { get; set; } = "";
    public string Difficulty { get; set; } = "";
    public int Rating { get; set; }
    public string Source { get; set; } = "";
    public string SourceUrl { get; set; } = "";
    public string NutritionalInfo { get; set; } = "";
    public List<string> Categories { get; set; } = new();
    public string Photo { get; set; } = "";
    public string PhotoHash { get; set; } = "";
    public string ImageUrl { get; set; } = "";
    public string Created { get; set; } = "";
    public bool OnFavorites { get; set; }
    /// Base64 JPEG of the photo while editing; null = no photo.
    [JsonIgnore(Condition = JsonIgnoreCondition.Never)]
    public string? PhotoData { get; set; }
}

public class CategoryCount
{
    public string Name { get; set; } = "";
    public int Count { get; set; }
}

public class TimerHint
{
    public string Label { get; set; } = "";
    public int Seconds { get; set; }
}

public class Step
{
    public int Number { get; set; }
    public string Text { get; set; } = "";
    public bool Heading { get; set; }
}

public class ImportReport
{
    public int Added { get; set; }
    public int Updated { get; set; }
    public int Files { get; set; }
    public List<string> Errors { get; set; } = new();
    public string Last { get; set; } = "";
}

public class GroceryItem
{
    public string Id { get; set; } = Guid.NewGuid().ToString().ToUpperInvariant();
    public string Name { get; set; } = "";
    public string Quantity { get; set; } = "";
    public string Aisle { get; set; } = "";
    public bool Checked { get; set; }
    public string Recipe { get; set; } = "";
}

public class GroceryList
{
    public string Id { get; set; } = Guid.NewGuid().ToString().ToUpperInvariant();
    public string Name { get; set; } = "";
    public List<GroceryItem> Items { get; set; } = new();
}

public class PantryItem
{
    public string Id { get; set; } = Guid.NewGuid().ToString().ToUpperInvariant();
    public string Name { get; set; } = "";
    public string Quantity { get; set; } = "";
    public string Aisle { get; set; } = "";
    public string Expires { get; set; } = "";
    public bool InStock { get; set; } = true;
}

public class Meal
{
    public string Id { get; set; } = Guid.NewGuid().ToString().ToUpperInvariant();
    public string Date { get; set; } = "";
    public int Slot { get; set; } = 2;
    public string RecipeUid { get; set; } = "";
    public string Name { get; set; } = "";
}

public class RecipeMenu
{
    public string Id { get; set; } = Guid.NewGuid().ToString().ToUpperInvariant();
    public string Name { get; set; } = "";
    public string Notes { get; set; } = "";
    public List<string> RecipeUids { get; set; } = new();
}

public class CookbookSettings
{
    public List<string> Pinned { get; set; } = new();
    public List<string> Categories { get; set; } = new();
    public string StorageFormat { get; set; } = "schema";
}

public record FormatOption(string Id, string Title, string Detail);
