using System.IO.Compression;

[assembly: System.Runtime.CompilerServices.InternalsVisibleTo("ScalarScope.FixtureTests")]

namespace ScalarScope.Services;

internal static class ArchiveLimits
{
    internal const long MaxEntry = 64L * 1024 * 1024;
    private const long MaxTotal = 128L * 1024 * 1024;

    internal static ZipArchive Open(string path)
    {
        if (new FileInfo(path).Length > MaxTotal)
            throw new InvalidDataException("Bundle exceeds 128 MiB.");
        var zip = ZipFile.OpenRead(path);
        try
        {
            if (zip.Entries.Count > 1024)
                throw new InvalidDataException("Too many bundle entries.");
            long remaining = MaxTotal;
            foreach (var entry in zip.Entries)
            {
                if (entry.Length > MaxEntry || entry.Length > remaining)
                    throw new InvalidDataException("Expanded bundle exceeds its size limit.");
                remaining -= entry.Length;
            }
            return zip;
        }
        catch
        {
            zip.Dispose();
            throw;
        }
    }

    internal static Stream Read(ZipArchiveEntry entry) => new LimitedStream(entry.Open(), Math.Min(MaxEntry, entry.Length));

    // Probe one byte beyond the limit so a truncated prefix never counts as a complete document.
    internal sealed class LimitedStream(Stream source, long limit) : Stream
    {
        private long remaining = limit;
        public override bool CanRead => true;
        public override bool CanSeek => false;
        public override bool CanWrite => false;
        public override long Length => throw new NotSupportedException();
        public override long Position { get => throw new NotSupportedException(); set => throw new NotSupportedException(); }
        public override void Flush() { }
        public override long Seek(long offset, SeekOrigin origin) => throw new NotSupportedException();
        public override void SetLength(long value) => throw new NotSupportedException();
        public override void Write(byte[] buffer, int offset, int count) => throw new NotSupportedException();

        private int Account(int count)
        {
            remaining -= count;
            if (remaining < 0)
                throw new InvalidDataException("Expanded stream exceeds its size limit.");
            return count;
        }

        public override int Read(byte[] buffer, int offset, int count) =>
            Account(source.Read(buffer, offset, (int)Math.Min(count, remaining + 1)));

        public override async ValueTask<int> ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default) =>
            Account(await source.ReadAsync(buffer[..(int)Math.Min(buffer.Length, remaining + 1)], cancellationToken));

        public override Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken) =>
            ReadAsync(buffer.AsMemory(offset, count), cancellationToken).AsTask();

        protected override void Dispose(bool disposing)
        {
            if (disposing) source.Dispose();
            base.Dispose(disposing);
        }
    }
}
