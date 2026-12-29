using Payouts.Api.Common;
using Payouts.Api.Database;

namespace Payouts.Api.Payouts;

public static class ListPayouts
{
    public sealed class Endpoint : IEndpoint
    {
        public void Map(IEndpointRouteBuilder app) => app.MapGet("/api/payouts", Handle);
    }

    public static IResult Handle(PayoutsDbContext db) => Results.Ok(db.Payouts.ToList());
}
