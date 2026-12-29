using Payouts.Domain;

namespace Payouts.Api.Common;

public sealed class MinAmountRule : IPayoutRule
{
    public bool Check(decimal amount) => amount > 0;
}
