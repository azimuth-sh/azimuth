namespace Payouts.Api.Common;

public static class LimitReader
{
    public static int Refresh(ILimitStore store, ICachedLimitStore cached)
    {
        var limit = store.Read("main");
        cached.Read("main");
        store.Write("main", limit);
        return limit;
    }
}
