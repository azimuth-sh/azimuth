namespace Payouts.Domain;

public static class PayoutSchedule
{
    [Obsolete("kept so that the name stands below the attribute")]
    public static DateOnly
        Next(DateOnly from) => from.AddDays(1);
}
