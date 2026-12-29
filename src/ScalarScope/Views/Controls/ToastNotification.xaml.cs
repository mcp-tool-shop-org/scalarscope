namespace ScalarScope.Views.Controls;

public partial class ToastNotification : ContentView
{
    private CancellationTokenSource? _hideCts;

    public ToastNotification()
    {
        InitializeComponent();
    }

    public async Task ShowAsync(string message, int durationMs = 1500)
    {
        // Cancel any pending hide
        _hideCts?.Cancel();
        var pending = _hideCts = new CancellationTokenSource();
        var access = ScalarScope.Services.AccessibilityService.Instance;
        var reduced = access.ReducedMotion;
        if (reduced || access.ScreenReaderMode) durationMs = Math.Max(8000, durationMs);

        messageLabel.Text = message;
        toastBorder.IsVisible = true;

        SemanticScreenReader.Default.Announce(message);
        toastBorder.CancelAnimations();
        if (reduced) toastBorder.Opacity = 1;
        else await toastBorder.FadeTo(1, 150);

        try
        {
            // Wait for duration
            await Task.Delay(durationMs, pending.Token);

            // Fade out
            if (!access.ReducedMotion) await toastBorder.FadeTo(0, 200);
            if (pending.IsCancellationRequested) return;
            toastBorder.IsVisible = false;
        }
        catch (TaskCanceledException)
        {
            // New message coming, ignore hide
        }
    }
}
