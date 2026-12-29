namespace Payouts.Api.Payouts;

public static class RefundPayout
{
    public static IResult Handle(Guid id) => Results.Ok(id);
}
