namespace Advent;

/// <summary>A grid position or direction. Y grows downwards.</summary>
public readonly record struct Point(int X, int Y)
{
    public static readonly Point Up = new(0, -1);
    public static readonly Point Down = new(0, 1);
    public static readonly Point Right = new(1, 0);

    public Point Left90 => new(Y, -X);

    public Point Right90 => new(-Y, X);

    public static Point operator +(Point a, Point b) => new(a.X + b.X, a.Y + b.Y);

    public static Point operator -(Point a) => new(-a.X, -a.Y);
}
