namespace Payouts.Api.Common;

public abstract class Entity
{
    public DateTime UpdatedAt { get; set; }

    public virtual string Describe() => "an entity";
}
