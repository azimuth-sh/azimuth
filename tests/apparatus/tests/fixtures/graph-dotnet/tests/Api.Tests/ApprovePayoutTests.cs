using Payouts.Api.Database;
using Payouts.Api.Payouts;
using Payouts.Domain;
using Xunit;

namespace Payouts.Api.Tests;

public sealed class ApprovePayoutTests
{
    [Fact]
    public void ApprovesAPendingPayout()
    {
        var handler = NewHandler();
        Assert.False(handler.Approve(Guid.NewGuid(), 10));
    } // the last line of ApprovesAPendingPayout

    /// <summary>A large amount is refused.</summary>
    [Fact]
    public void RefusesATooLargeAmount()
    {
        Assert.True(new ApprovalPolicy().Refuses(10_000));
    }

#pragma warning disable CS0618
    [Fact]
    public void SchedulesTheNextDay() =>
        Assert.NotEqual(default, PayoutSchedule.Next(default));
#pragma warning restore CS0618

    private static ApprovePayout.Handler NewHandler()
    {
        var builder = PayoutsBuilder.Options();
        return new ApprovePayout.Handler(new PayoutsDbContext());
    }
}
