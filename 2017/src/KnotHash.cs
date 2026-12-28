using System.Text;

namespace Advent;

/// <summary>The hash from day 10, which day 14 uses again.</summary>
public static class KnotHash
{
    private const int Rounds = 64;
    private const int BlockSize = 16;
    private static readonly byte[] Suffix = [17, 31, 73, 47, 23];

    /// <summary>The 16 bytes of the dense hash.</summary>
    public static byte[] Compute(string text)
    {
        int[] lengths = [.. Encoding.ASCII.GetBytes(text), .. Suffix];
        var ring = Tie(lengths, 256, Rounds);
        return [.. ring.Chunk(BlockSize).Select(block => (byte)block.Aggregate((a, b) => a ^ b))];
    }

    /// <summary>Reverse a span of the ring for each length, moving further along after each one.</summary>
    public static int[] Tie(int[] lengths, int size, int rounds)
    {
        var ring = Enumerable.Range(0, size).ToArray();
        var position = 0;
        var skip = 0;
        for (var round = 0; round < rounds; round++)
        {
            foreach (var length in lengths)
            {
                for (int i = position, j = position + length - 1; i < j; i++, j--)
                {
                    (ring[i % size], ring[j % size]) = (ring[j % size], ring[i % size]);
                }
                position = (position + length + skip++) % size;
            }
        }
        return ring;
    }
}
