namespace Payouts.Api.Common;

public static class TypeList
{
    public static void Add<TFirst, TLast>() => Console.WriteLine(typeof(TFirst).Name + typeof(TLast).Name);
}
