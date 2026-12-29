using Microsoft.EntityFrameworkCore;
using Payouts.Api.Database.Configurations;
using Payouts.Api.Domain;

namespace Payouts.Api.Database;

public sealed class PayoutsDbContext : DbContext
{
    public DbSet<Payout> Payouts => Set<Payout>();

    public DbSet<PayoutLimit> PayoutLimits => Set<PayoutLimit>();

    protected override void OnModelCreating(ModelBuilder modelBuilder) =>
        modelBuilder.ApplyConfiguration(new PayoutConfiguration());
}
