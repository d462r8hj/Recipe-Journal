// Bridge to the Rust core (rezeptbuch_core.dll): one JSON request in, one JSON answer out.
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace RecipeJournal;

public sealed class CoreException(string message) : Exception(message);

public static class Core
{
    [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)]
    static extern IntPtr rb_call(byte[] utf8Json);

    [DllImport("rezeptbuch_core", CallingConvention = CallingConvention.Cdecl)]
    static extern void rb_free(IntPtr answer);

    /// JSON of the core uses snake_case; C# models use PascalCase.
    public static readonly JsonSerializerOptions Json = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
        PropertyNameCaseInsensitive = true,
        NumberHandling = System.Text.Json.Serialization.JsonNumberHandling.AllowReadingFromString,
    };

    /// Sends `{"cmd": ..., ...}` (an anonymous object or JsonObject) and returns the `data` of the answer.
    public static JsonNode? Call(object request)
    {
        var text = request is JsonNode n ? n.ToJsonString() : JsonSerializer.Serialize(request, Json);
        var bytes = Encoding.UTF8.GetBytes(text + "\0");
        var ptr = rb_call(bytes);
        if (ptr == IntPtr.Zero) throw new CoreException("No answer from the core");
        string answer;
        try { answer = Marshal.PtrToStringUTF8(ptr) ?? ""; }
        finally { rb_free(ptr); }
        var root = JsonNode.Parse(answer) as JsonObject ?? throw new CoreException("Invalid answer from the core");
        if (root["ok"]?.GetValue<bool>() == true) return root["data"];
        throw new CoreException(root["error"]?.GetValue<string>() ?? "Unknown error");
    }

    public static T Get<T>(object request) where T : new()
    {
        var data = Call(request);
        return data is null ? new T() : data.Deserialize<T>(Json) ?? new T();
    }

    public static List<T> List<T>(object request)
    {
        var data = Call(request);
        return data is null ? new List<T>() : data.Deserialize<List<T>>(Json) ?? new List<T>();
    }

    public static string Str(object request) => Call(request)?.GetValue<string>() ?? "";

    public static JsonNode ToNode<T>(T value) => JsonSerializer.SerializeToNode(value, Json) ?? new JsonObject();
}
