using Payouts.Api.Common;

namespace Payouts.Api.Payouts;

public static class ManageLimits
{
    public sealed class Endpoint : IEndpoint
    {
        public void Map(IEndpointRouteBuilder app)
        {
            app.MapGet("/api/limits", () => Results.Ok());
            app.MapPost("/api/limits", () => Results.Ok());
            app.MapPut("/api/limits/{id}", (Guid id) => Results.Ok(id));
            app.MapPatch("/api/limits/{id}/raise", (Guid id) => Results.Ok(id));
            app.MapDelete("/api/limits/{id}", (Guid id) => Results.Ok(id));
            app.MapMethods("/api/limits/{id}/flags", new[] { "PUT", "DELETE" }, (Guid id) => Results.Ok(id));
        }
    }
}
