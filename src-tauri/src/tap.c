// Keep the Core Graphics types, constants and callback ABI in the macOS SDK.
#include <ApplicationServices/ApplicationServices.h>
#include <stdbool.h>

bool trusted(bool prompt) {
    if (!prompt) return AXIsProcessTrusted();
    const void *key = kAXTrustedCheckOptionPrompt;
    const void *value = kCFBooleanTrue;
    CFDictionaryRef options = CFDictionaryCreate(NULL, &key, &value, 1, NULL, NULL);
    bool result = AXIsProcessTrustedWithOptions(options);
    CFRelease(options);
    return result;
}

typedef bool (*FilterKey)(void *, uint16_t, uint64_t, bool, bool, bool, bool);
typedef bool (*KeepRunning)(void *);

struct Listener {
    void *state;
    FilterKey filter;
    bool interrupted;
};

static CGEventRef receive(CGEventTapProxy proxy, CGEventType type,
                          CGEventRef event, void *context) {
    (void)proxy;
    struct Listener *listener = context;
    if (type == kCGEventTapDisabledByTimeout || type == kCGEventTapDisabledByUserInput) {
        listener->interrupted = true;
        CFRunLoopStop(CFRunLoopGetCurrent());
        return event;
    }
    if (!event || (type != kCGEventKeyDown && type != kCGEventKeyUp)) return event;
    CGEventFlags flags = CGEventGetFlags(event);
    bool shortcut = flags & (kCGEventFlagMaskCommand | kCGEventFlagMaskControl |
                             kCGEventFlagMaskAlternate | kCGEventFlagMaskSecondaryFn);
    bool drop = listener->filter(listener->state,
        CGEventGetIntegerValueField(event, kCGKeyboardEventKeycode),
        CGEventGetTimestamp(event), type == kCGEventKeyDown,
        CGEventGetIntegerValueField(event, kCGKeyboardEventAutorepeat) != 0,
        shortcut, (flags & kCGEventFlagMaskShift) != 0);
    return drop ? NULL : event;
}

// The caller owns state for the whole call. Dispatch and teardown are synchronous
// on this thread. A disabled tap returns to Rust for recovery with fresh key state.
void listen_keys(void *state, FilterKey filter, KeepRunning keep_running) {
    struct Listener listener = {state, filter, false};
    CGEventMask mask = CGEventMaskBit(kCGEventKeyDown) | CGEventMaskBit(kCGEventKeyUp);
    CFMachPortRef tap = CGEventTapCreate(kCGSessionEventTap, kCGHeadInsertEventTap,
        kCGEventTapOptionDefault, mask, receive, &listener);
    if (!tap) return;
    CFRunLoopSourceRef source = CFMachPortCreateRunLoopSource(NULL, tap, 0);
    if (source) {
        CFRunLoopRef loop = CFRunLoopGetCurrent();
        CFRunLoopAddSource(loop, source, kCFRunLoopDefaultMode);
        CGEventTapEnable(tap, true);
        while (!listener.interrupted && CGEventTapIsEnabled(tap) && keep_running(state)) {
            if (CFRunLoopRunInMode(kCFRunLoopDefaultMode, 1.0, false) == kCFRunLoopRunFinished)
                break;
        }
        CFRunLoopRemoveSource(loop, source, kCFRunLoopDefaultMode);
        CFRelease(source);
    }
    CFMachPortInvalidate(tap);
    CFRelease(tap);
}
