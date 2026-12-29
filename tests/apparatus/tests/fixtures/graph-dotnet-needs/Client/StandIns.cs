using System.Net.Http;

namespace Payouts.Api.Client;

// Stand-ins for client and test libraries. A `[[need]]` entry of the tests picks calls on them out.

public static class Site
{
    public static Uri WebsiteUrl { get; } = new("http://localhost/");

    public static Uri ExportsUrl { get; } = new("http://localhost/");
}

public sealed class Wire
{
    public void Get(string path) { }

    public void Post(string path) { }
}

public sealed class Unlisted
{
    public void Get(string path) { }
}

public sealed class Twin
{
    public void Get(string path) { }
}

public static class Web
{
    public static void Fetch(string path) { }
}

public sealed class Beacon
{
    public void Get(string path) { }
}

public sealed class Grpc
{
    public void Post(string method) { }
}

public sealed class Dispatcher
{
    public void Dispatch(string path) { }

    public void Forward(string path) { }
}

public sealed class Routed
{
    public void Get(string tag, string path) { }
}

public sealed class Custom
{
    public void Send(HttpMethod method, string path) { }

    public void Send(string method, string path) { }
}

public sealed class Chain
{
    public Chain Method(string method) => this;

    public Chain Uri(string path) => this;
}

public sealed class Page
{
    public string Url => "";

    public Task GotoAsync(string url) => Task.CompletedTask;

    public Task ClickAsync(string selector) => Task.CompletedTask;

    public Task WaitForPathAsync(string path) => Task.CompletedTask;

    public Task WaitForURLAsync(string glob) => Task.CompletedTask;

    public Task ToHaveURLAsync(System.Text.RegularExpressions.Regex pattern) => Task.CompletedTask;
}

public sealed class OtherPage
{
    public Task WaitForURLAsync(string glob) => Task.CompletedTask;
}
