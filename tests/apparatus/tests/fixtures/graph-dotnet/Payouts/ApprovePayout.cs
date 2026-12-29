using Payouts.Api.Common;
using Payouts.Api.Database;
using Payouts.Api.Domain;

namespace Payouts.Api.Payouts;

public static class ApprovePayout
{
    public sealed class Endpoint : IEndpoint
    {
        public void Map(IEndpointRouteBuilder app) => app.MapPost("/api/payouts/{id:guid}/approve", Handle);

        private static IResult Handle(Guid id, Request request, Handler handler) =>
            handler.Approve(id, request.Amount) ? Results.Ok() : Results.BadRequest();
    }

    public sealed record Request(decimal Amount, string Note);

    public sealed class Handler(PayoutsDbContext db)
    {
        public bool Approve(Guid id, decimal amount)
        {
            var policy = new ApprovalPolicy();
            var payout = db.Payouts.Find(id);
            if (payout is null)
            {
                return false;
            }

            Audit.Record(db, payout, id, payout.Describe());
            return policy.Allows(amount);
        }

        public bool Exceeds(PayoutLimit? limit) => limit is not null;
    }
}
