using Payouts.Api.Common;

namespace Payouts.Api.Payouts;

public static class ServeReports
{
    public sealed class Endpoint : IEndpoint
    {
        public void Map(IEndpointRouteBuilder app)
        {
            app.MapFallback("/api/fallback", () => Results.NotFound());
            app.MapGet("/api/files/{**path}", (string path) => Results.Ok(path));
        }
    }
}
