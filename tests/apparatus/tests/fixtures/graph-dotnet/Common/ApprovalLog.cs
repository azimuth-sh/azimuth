using Payouts.Api.Domain;

namespace Payouts.Api.Common;

public static class ApprovalLog
{
    public static void Write(string text) => Console.WriteLine(text);

    public static void Note(Payout payout) => Console.WriteLine(payout.Id);
}
