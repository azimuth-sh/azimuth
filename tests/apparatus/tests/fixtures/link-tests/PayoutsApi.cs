using System.Text;
using Azimuth.Context;
using Grpc.AspNetCore.Server;
using Grpc.Core;
using Grpc.Net.Client;
using Microsoft.AspNetCore.Builder;
using Microsoft.AspNetCore.Hosting;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.TestHost;
using Microsoft.Extensions.DependencyInjection;

namespace Api.LinkTests;

// `api` of the invented payouts product, hosted inside the test process. It registers the context
// library as a product's host does; nothing here names the harness log.
public static class PayoutsApi
{
    public static async Task<WebApplication> Start()
    {
        var builder = WebApplication.CreateBuilder();
        builder.WebHost.UseTestServer();
        builder.Configuration.AddAzimuthContext("api", () => true, map => map.Key("payouts.instant", "Features:Payouts:Instant"));
        builder.Services.AddGrpc();
        var app = builder.Build();
        app.MapPost("/api/payouts", () => Results.Ok());
        app.MapPost("/api/payouts/{id:guid}/approve", (Guid id) => Results.Ok());
        app.MapGet("/api/warmup", () => Results.Ok());
        app.MapGrpcService<PayoutsGrpc>();
        await app.StartAsync();
        return app;
    }

    public static async Task CreateAPayout(WebApplication app)
    {
        using var client = app.GetTestClient();
        (await client.PostAsync("/api/payouts", null)).EnsureSuccessStatusCode();
    }

    public static async Task ApproveAPayout(WebApplication app)
    {
        using var client = app.GetTestClient();
        (await client.PostAsync($"/api/payouts/{Guid.NewGuid()}/approve", null)).EnsureSuccessStatusCode();
    }

    public static async Task ApproveOverGrpc(WebApplication app)
    {
        var server = app.GetTestServer();
        using var channel = GrpcChannel.ForAddress(server.BaseAddress, new GrpcChannelOptions { HttpHandler = new ResponseVersion(server.CreateHandler()) });
        await channel.CreateCallInvoker().AsyncUnaryCall(PayoutsGrpc.ApproveMethod, null, default, "payout-1");
    }

    // The test server answers with HTTP/1.1, which the gRPC client refuses.
    private sealed class ResponseVersion(HttpMessageHandler inner) : DelegatingHandler(inner)
    {
        protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
        {
            var response = await base.SendAsync(request, cancellationToken);
            response.Version = request.Version;
            return response;
        }
    }
}

[BindServiceMethod(typeof(PayoutsGrpc), nameof(Bind))]
public class PayoutsGrpc
{
    private static readonly Marshaller<string> Text = Marshallers.Create(Encoding.UTF8.GetBytes, Encoding.UTF8.GetString);

    public static readonly Method<string, string> ApproveMethod = new(MethodType.Unary, "payouts.v1.Payouts", "Approve", Text, Text);

    public static void Bind(ServiceBinderBase binder, PayoutsGrpc? service) =>
        binder.AddMethod(ApproveMethod, service is null ? null : new UnaryServerMethod<string, string>(service.Approve));

    public virtual Task<string> Approve(string request, ServerCallContext context) => Task.FromResult("approved");
}
