namespace Payouts.Api.Payouts;

public sealed class ApprovalPolicy
{
    public bool Allows(decimal amount) => amount < 1000;

    public bool Refuses(decimal amount) => !Allows(amount);
}
