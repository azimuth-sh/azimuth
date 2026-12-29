namespace Payouts.Api.Payouts;

public static class RefundRoutes
{
    public static void MapRefunds(this IEndpointRouteBuilder group) =>
        group.MapPost("/{id:guid}/refund", RefundPayout.Handle);
}
