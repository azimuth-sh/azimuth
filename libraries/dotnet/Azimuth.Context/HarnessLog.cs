using System.Diagnostics;
using System.Security.Cryptography;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;
using Microsoft.Extensions.Configuration;

namespace Azimuth.Context;

// The library references no web framework, so that a worker or a console program can use it. It
// reaches the host through the diagnostic events that the framework raises, and reads their
// payloads by name.
internal static class HarnessLog
{
    private const string Hosting = "Microsoft.Extensions.Hosting";
    private const string AspNetCore = "Microsoft.AspNetCore";
    private const string HostBuilt = "HostBuilt";
    private const string EndpointMatched = "Microsoft.AspNetCore.Routing.EndpointMatched";

    private static readonly HashSet<string> Written = new();
    private static readonly object Starting = new();
    private static string? folder;

    public static void Start()
    {
        var reads = Environment.GetEnvironmentVariable("AZIMUTH_READS");
        if (reads is null)
        {
            return;
        }
        lock (Starting)
        {
            if (folder is not null)
            {
                return;
            }
            folder = Path.Combine(reads, "links");
            DiagnosticListener.AllListeners.Subscribe(new Observer<DiagnosticListener>(listener =>
            {
                if (listener.Name == Hosting)
                {
                    listener.Subscribe(new Observer<KeyValuePair<string, object?>>(CarryTheTestIntoTestServer), name => name == HostBuilt);
                }
                else if (listener.Name == AspNetCore)
                {
                    listener.Subscribe(new Observer<KeyValuePair<string, object?>>(Record), name => name == EndpointMatched);
                }
            }));
        }
    }

    // The test server answers a request outside the caller's execution context unless it is told
    // otherwise, and the running test's name lives in that context.
    private static void CarryTheTestIntoTestServer(KeyValuePair<string, object?> written)
    {
        var testServer = Type.GetType("Microsoft.AspNetCore.TestHost.TestServer, Microsoft.AspNetCore.TestHost");
        var serverType = Type.GetType("Microsoft.AspNetCore.Hosting.Server.IServer, Microsoft.AspNetCore.Hosting.Server.Abstractions");
        if (written.Key != HostBuilt || written.Value is null || testServer is null || serverType is null)
        {
            return;
        }
        var services = (IServiceProvider)written.Value.GetType().GetProperty("Services")!.GetValue(written.Value)!;
        var server = services.GetService(serverType);
        if (testServer.IsInstanceOfType(server))
        {
            testServer.GetProperty("PreserveExecutionContext")!.SetValue(server, true);
        }
    }

    private static void Record(KeyValuePair<string, object?> written)
    {
        if (written.Key != EndpointMatched || written.Value is null || LinkRecording.Name is not { } test)
        {
            return;
        }
        dynamic context = written.Value;
        // Over a socket the context is that of whoever started the listener, which may be another
        // test. Only a request held in memory carries its caller's test.
        if (context.Connection.RemoteIpAddress is not null || context.Connection.LocalPort != 0)
        {
            return;
        }
        var services = (IServiceProvider)context.RequestServices;
        if (services.GetService(typeof(IConfiguration)) is not IConfigurationRoot configuration
            || configuration.Providers.OfType<AppliedValuesProvider>().LastOrDefault() is not { } registered)
        {
            return;
        }
        var getEndpoint = Type.GetType("Microsoft.AspNetCore.Http.EndpointHttpContextExtensions, Microsoft.AspNetCore.Http.Abstractions")!.GetMethod("GetEndpoint")!;
        object? endpoint = getEndpoint.Invoke(null, [written.Value]);
        if (endpoint is null || Link(endpoint, (string)context.Request.Method) is not { } link)
        {
            return;
        }
        Write(test, link.Kind, $"{registered.Component}: {link.Address}");
    }

    private static (string Kind, string Address)? Link(object endpoint, string method)
    {
        var metadata = (IEnumerable<object>)((dynamic)endpoint).Metadata;
        var grpc = metadata.LastOrDefault(item => item.GetType().FullName == "Grpc.AspNetCore.Server.GrpcMethodMetadata");
        if (grpc is not null)
        {
            string name = ((dynamic)grpc).Method.FullName;
            return ("grpc", name.TrimStart('/'));
        }
        if (endpoint.GetType().GetProperty("RoutePattern")?.GetValue(endpoint) is not { } pattern)
        {
            return null;
        }
        string? route = ((dynamic)pattern).RawText;
        return route is null ? null : ("route", $"{method} /{WithoutConstraints(route).Trim('/')}");
    }

    /// <summary>The route with each parameter reduced to its name, as <c>{id}</c> for <c>{id:guid}</c>.</summary>
    private static string WithoutConstraints(string route)
    {
        var text = new StringBuilder();
        for (var at = 0; at < route.Length; at++)
        {
            // A doubled brace is a literal one.
            if (route[at] != '{' || (at + 1 < route.Length && route[at + 1] == '{'))
            {
                text.Append(route[at]);
                if (route[at] is '{' or '}')
                {
                    at++;
                }
                continue;
            }
            var depth = 0;
            var end = at;
            for (; end < route.Length; end++)
            {
                if (route[end] == '{')
                {
                    depth++;
                }
                else if (route[end] == '}' && --depth == 0)
                {
                    break;
                }
            }
            var inside = route[(at + 1)..Math.Min(end, route.Length)].TrimStart('*');
            var stop = inside.IndexOfAny([':', '=', '?']);
            text.Append('{').Append(stop < 0 ? inside : inside[..stop]).Append('}');
            at = end;
        }
        return text.ToString();
    }

    private static void Write(string test, string kind, string address)
    {
        var record = JsonSerializer.Serialize(
            new Dictionary<string, string> { ["test"] = test, ["kind"] = kind, ["address"] = address },
            new JsonSerializerOptions { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping });
        var file = Convert.ToHexStringLower(SHA256.HashData(Encoding.UTF8.GetBytes(record))) + ".json";
        // Held while writing, so a second request of the same link returns only after the file stands.
        lock (Written)
        {
            if (Written.Contains(file))
            {
                return;
            }
            Directory.CreateDirectory(folder!);
            File.WriteAllText(Path.Combine(folder!, file), record);
            Written.Add(file);
        }
    }

    private sealed class Observer<T>(Action<T> next) : IObserver<T>
    {
        public void OnNext(T value) => next(value);

        public void OnError(Exception error)
        {
        }

        public void OnCompleted()
        {
        }
    }
}
