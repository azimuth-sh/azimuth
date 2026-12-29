using Payouts.Api.Common;

namespace Payouts.Api.Domain;

public sealed class PayoutLimit : Entity
{
    public Guid Id { get; set; }

    public decimal Amount { get; set; }
}
