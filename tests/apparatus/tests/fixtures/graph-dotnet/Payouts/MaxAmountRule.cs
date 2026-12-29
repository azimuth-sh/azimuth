using Payouts.Domain;

namespace Payouts.Api.Payouts;

public sealed class MaxAmountRule : IPayoutRule
{
    public bool Check(decimal amount) => amount < 5000;
}
