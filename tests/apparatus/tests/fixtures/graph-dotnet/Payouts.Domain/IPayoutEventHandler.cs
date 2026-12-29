namespace Payouts.Domain;

public interface IPayoutEventHandler<T>
{
    void Handle(T payoutEvent);
}
