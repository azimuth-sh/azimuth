namespace Payouts.Domain;

public interface IPayoutRule
{
    bool Check(decimal amount);
}
