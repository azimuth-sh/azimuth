using System.Net;
using System.Net.Sockets;
using System.Text.Json;
using Microsoft.AspNetCore.Builder;
using Microsoft.AspNetCore.TestHost;
using Xunit;

namespace Api.LinkTests;

// Each test is one scenario with its own Check id, so a test of Azimuth asks for the ones it needs.
public class PayoutLinksTests
{
    private static string Folder =>
        Environment.GetEnvironmentVariable("AZIMUTH_READS") ?? throw new InvalidOperationException("AZIMUTH_READS is not set");

    private static string Links => Path.Combine(Folder, "links");

    [Fact]
    [Trait("Check", "creates-and-approves-a-payout")]
    public async Task CreatesAndApprovesAPayout()
    {
        await using var app = await PayoutsApi.Start();
        await PayoutsApi.CreateAPayout(app);
        await PayoutsApi.ApproveAPayout(app);
    }

    [Fact]
    [Trait("Check", "approves-over-grpc")]
    public async Task ApprovesAPayoutOverGrpc()
    {
        await using var app = await PayoutsApi.Start();
        await PayoutsApi.ApproveOverGrpc(app);
    }

    // The adapter removes the folder after the launch, so the test hands on what it finds in it as
    // a read of `api`.
    [Fact]
    [Trait("Check", "records-are-in-the-folder")]
    public async Task TheRecordsOfTheseRequestsAreInTheFolder()
    {
        await using (var app = await PayoutsApi.Start())
        {
            await PayoutsApi.ApproveAPayout(app);
            await app.StopAsync();
        }
        var found = Directory.Exists(Links)
            ? Directory.GetFiles(Links, "*", SearchOption.AllDirectories).Select(File.ReadAllText).ToArray()
            : [];
        var read = new Dictionary<string, object?>
        {
            ["name"] = "api",
            ["phase"] = "looked",
            ["report"] = new Dictionary<string, object?> { ["records"] = found },
        };
        File.WriteAllText(Path.Combine(Folder, "looked.json"), JsonSerializer.Serialize(read));
    }

    [Fact]
    [Trait("Check", "writes-into-links")]
    public void WritesAFileThatIsNoReadIntoLinks()
    {
        Directory.CreateDirectory(Links);
        File.WriteAllText(Path.Combine(Links, "note.json"), "{}");
    }

    // A listener that is no ASP.NET Core host stands for a website that already runs.
    [Fact]
    [Trait("Check", "a-journey-against-a-running-stack")]
    public async Task AJourneyAgainstARunningStack()
    {
        var probe = new TcpListener(IPAddress.Loopback, 0);
        probe.Start();
        var port = ((IPEndPoint)probe.LocalEndpoint).Port;
        probe.Stop();
        using var website = new HttpListener();
        website.Prefixes.Add($"http://127.0.0.1:{port}/");
        website.Start();
        var served = Task.Run(async () => (await website.GetContextAsync()).Response.Close());
        using var client = new HttpClient();
        (await client.GetAsync($"http://127.0.0.1:{port}/payouts")).EnsureSuccessStatusCode();
        await served;
    }
}

// The host answers a warm-up request before any test starts.
public sealed class WarmedHost : IAsyncLifetime
{
    public WebApplication App { get; private set; } = null!;

    public async Task InitializeAsync()
    {
        App = await PayoutsApi.Start();
        using var client = App.GetTestClient();
        (await client.GetAsync("/api/warmup")).EnsureSuccessStatusCode();
    }

    public async Task DisposeAsync() => await App.DisposeAsync();
}

public class WarmedHostTests(WarmedHost host) : IClassFixture<WarmedHost>
{
    [Fact]
    [Trait("Check", "creates-after-a-warm-up")]
    public async Task CreatesAPayoutAfterAWarmUp() => await PayoutsApi.CreateAPayout(host.App);
}
