using Payouts.Api.Common;

namespace Payouts.Api.Domain;

public sealed class Payout : Entity
{
    public Guid Id { get; set; }

    public decimal Amount { get; set; }

    public override string Describe() => "a payout";

    public decimal Total() => Amount;
}
