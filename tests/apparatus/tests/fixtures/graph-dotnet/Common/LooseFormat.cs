using Payouts.Api.Domain;

namespace Payouts.Api.Common;

public sealed class LooseFormat
{
    public string Write(Payout payout) => payout.Id.ToString();
}
