namespace Payouts.Api.Payouts;

public static class ApprovePayout
{
    public sealed class Handler(IConfiguration configuration)
    {
        public bool Approve(decimal amount) => amount <= configuration.GetValue<decimal>("Payouts:Limits");
    }
}
