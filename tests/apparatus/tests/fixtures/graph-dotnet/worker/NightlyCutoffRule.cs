using Payouts.Domain;

namespace Payouts.Worker;

public sealed class NightlyCutoffRule : IPayoutRule
{
    public bool Check(decimal amount) => amount < 100;
}
