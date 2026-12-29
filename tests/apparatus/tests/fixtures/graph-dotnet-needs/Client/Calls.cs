using System.Net.Http;
using System.Net.Http.Json;
using System.Net.Sockets;

namespace Payouts.Api.Client;

public sealed record Holder(Guid Id);

public static class Calls
{
    public static async Task Read(HttpClient client, IHttpClientFactory factory, Holder holder, Guid id, string month, HttpRequestMessage message)
    {
        await client.GetAsync("/api/read");
        await client.PostAsJsonAsync("/api/posted", new { });
        await client.GetFromJsonAsync<object>("/api/fetched-json");
        await client.GetAsync($"/api/payouts/{id}");
        await client.GetAsync($"/api/payouts/{holder.Id}/history");
        await client.GetAsync($"/api/payouts/export-{month}.csv");
        await factory.CreateClient("bank").GetAsync("/api/transfers");
        var bank = factory.CreateClient("bank");
        await bank.GetAsync("/api/held-transfers");
        await client.GetAsync(new Uri(Site.WebsiteUrl, "sitemap.xml"));
        await client.GetAsync("http://ledger.internal/api/entries");
        await client.GetAsync(Environment.GetEnvironmentVariable("PAYOUTS_ROUTE"));
        await client.SendAsync(message);
    }

    public static async Task ReadEach(HttpClient client, Guid[] payouts)
    {
        foreach (var payout in payouts)
        {
            await client.GetAsync($"/api/looped/{payout}");
        }
    }

    public static void ReadStandIns(Wire wire, Unlisted unlisted, Twin twin, Beacon beacon, Grpc grpc)
    {
        wire.Get("/api/wired");
        wire.Post("/api/wired-post");
        unlisted.Get("/api/unlisted");
        twin.Get("/api/twin");
        Web.Fetch("/api/function");
        beacon.Get("/api/beacon");
        grpc.Post("/payouts.v1.Payouts/Approve");
    }

    public static void Send(Dispatcher dispatcher, Routed routed, Custom custom, Chain chain)
    {
        dispatcher.Dispatch("/api/dispatched");
        dispatcher.Forward("/api/forwarded");
        routed.Get("/tag", "/api/routed");
        custom.Send(HttpMethod.Post, "/api/custom");
        custom.Send("DELETE", "/api/custom-removed");
        chain.Method("PUT").Uri("/api/chained");
    }

    public static void Listen(Socket socket)
    {
        socket.Send(new byte[1]);
    }
}
