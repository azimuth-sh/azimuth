namespace Payouts.Api.Payouts;

public static class PayoutRoutes
{
    public static void Map(IEndpointRouteBuilder group) => group.MapGet("/{id:guid}", GetPayout.Handle);
}
