using Payouts.Api.Common;

namespace Payouts.Api.Payouts;

public sealed class ExportPayouts : IEndpoint
{
    public void Map(IEndpointRouteBuilder app) => app.MapGet("/api/payouts/export", () => Results.Ok());
}
