namespace Payouts.Domain;

public sealed record PayoutApproved(Guid Id)
{
    public static PayoutApproved None() => new PayoutApproved(Guid.Empty);
}
