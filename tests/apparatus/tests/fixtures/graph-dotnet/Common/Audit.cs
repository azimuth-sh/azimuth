using Payouts.Api.Database;
using Payouts.Api.Domain;
using Payouts.Domain;

namespace Payouts.Api.Common;

public static class Audit
{
    public static void Record(PayoutsDbContext db, Payout payout, Guid id, string reason)
    {
        var money = new Money(payout.Amount);
        ApprovalLog.Write("recorded");
        ApprovalLog.Write($"recorded {id}");
        ApprovalLog.Write(Messages.Approved);
        ApprovalLog.Write(reason);
        ApprovalLog.Note(payout);
        db.Add(payout);
        TypeList.Add<Money, Payout>();
    }
}
