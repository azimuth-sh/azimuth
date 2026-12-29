namespace Payouts.Api.Common;

public static partial class Ledger
{
    public static int Total() => Count() * 2;
}
