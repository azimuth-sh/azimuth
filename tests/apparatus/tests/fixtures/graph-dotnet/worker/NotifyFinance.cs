using Payouts.Domain;

namespace Payouts.Worker;

public sealed class NotifyFinance : IPayoutEventHandler<PayoutApproved>
{
    public void Handle(PayoutApproved payoutEvent) => Console.WriteLine(payoutEvent.Id);
}
