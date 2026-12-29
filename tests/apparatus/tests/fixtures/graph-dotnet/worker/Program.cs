using Payouts.Domain;
using Payouts.Worker;

#pragma warning disable CS0618
var next = PayoutSchedule.Next(DateOnly.FromDateTime(DateTime.UtcNow));
IPayoutRule rule = new NightlyCutoffRule();
new NotifyFinance().Handle(new PayoutApproved(Guid.NewGuid()));
Console.WriteLine($"{next} {rule.Check(1)}");
