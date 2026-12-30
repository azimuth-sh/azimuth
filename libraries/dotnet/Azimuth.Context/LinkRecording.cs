using System.ComponentModel;

namespace Azimuth.Context;

/// <summary>
/// The name under which the links served in this execution context are recorded. The package
/// compiles into an xUnit project the few lines that set it, so nobody writes a call of this.
/// </summary>
[EditorBrowsable(EditorBrowsableState.Never)]
public static class LinkRecording
{
    private static readonly AsyncLocal<string?> Current = new();

    public static string? Name
    {
        get => Current.Value;
        set => Current.Value = value;
    }
}
