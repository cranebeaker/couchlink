// Focus faking: the copy always believes its window is the foreground, active and focused window, and the
// deactivate messages the system sends when another copy is clicked are turned into "still active".
//
// Same idea as ProtoInput's FocusHook / WindowActivate filters (MIT, see THIRD_PARTY.md). WM_ACTIVATE is usually
// *sent*, not posted, so besides filtering GetMessage/PeekMessage we subclass every top-level window the process
// creates and fix the messages in front of the game's own window procedure.
#include <cwchar>

#include "common.h"

namespace cl {
namespace {

std::atomic<HWND> g_main{nullptr};
std::atomic<ULONGLONG> g_last_scan{0};
const wchar_t kProp[] = L"CouchlinkOrigProc";

HWND(WINAPI* o_GetForegroundWindow)() = nullptr;
HWND(WINAPI* o_GetActiveWindow)() = nullptr;
HWND(WINAPI* o_GetFocus)() = nullptr;
BOOL(WINAPI* o_SetForegroundWindow)(HWND) = nullptr;
HWND(WINAPI* o_CreateWindowExW)(DWORD, LPCWSTR, LPCWSTR, DWORD, int, int, int, int, HWND, HMENU, HINSTANCE, LPVOID) = nullptr;
HWND(WINAPI* o_CreateWindowExA)(DWORD, LPCSTR, LPCSTR, DWORD, int, int, int, int, HWND, HMENU, HINSTANCE, LPVOID) = nullptr;

bool IsSystemHelperClass(HWND h) {
    wchar_t cls[64] = {};
    GetClassNameW(h, cls, ARRAYSIZE(cls));
    return _wcsicmp(cls, L"IME") == 0 || _wcsicmp(cls, L"MSCTFIME UI") == 0 || _wcsicmp(cls, L"Default IME") == 0;
}

struct FindCtx {
    DWORD pid;
    HWND best = nullptr;
    long long area = 0;
};

BOOL CALLBACK EnumProc(HWND h, LPARAM lp) {
    FindCtx* c = reinterpret_cast<FindCtx*>(lp);
    DWORD pid = 0;
    GetWindowThreadProcessId(h, &pid);
    if (pid != c->pid || !IsWindowVisible(h) || GetWindow(h, GW_OWNER) != nullptr || IsSystemHelperClass(h)) return TRUE;
    RECT r;
    if (!GetWindowRect(h, &r)) return TRUE;
    long long area = static_cast<long long>(r.right - r.left) * (r.bottom - r.top);
    if (area > c->area || !c->best) {
        c->area = area;
        c->best = h;
    }
    return TRUE;
}

}  // namespace

// The largest visible top-level window of this process; nullptr until there is one.
HWND FindMainWindow() {
    HWND h = g_main.load();
    if (h && IsWindow(h) && IsWindowVisible(h)) return h;
    ULONGLONG now = GetTickCount64();
    ULONGLONG last = g_last_scan.load();
    if (now - last < 100 && last != 0) return nullptr;
    g_last_scan = now;
    FindCtx ctx;
    ctx.pid = GetCurrentProcessId();
    EnumWindows(EnumProc, reinterpret_cast<LPARAM>(&ctx));
    g_main = ctx.best;
    return ctx.best;
}

namespace {

HWND MainWindow() { return FindMainWindow(); }

HWND WINAPI d_GetForegroundWindow() {
    Bump(C_FOCUS_QUERY);
    HWND h = MainWindow();
    return h ? h : o_GetForegroundWindow();
}
HWND WINAPI d_GetActiveWindow() {
    Bump(C_FOCUS_QUERY);
    HWND h = MainWindow();
    return h ? h : o_GetActiveWindow();
}
HWND WINAPI d_GetFocus() {
    Bump(C_FOCUS_QUERY);
    HWND h = MainWindow();
    return h ? h : o_GetFocus();
}
BOOL WINAPI d_SetForegroundWindow(HWND h) {
    // A copy must never pull the foreground away from the player's real window.
    (void)h;
    return TRUE;
}

// Rewrites a "you lost focus" message into "you have focus". Returns true when something was changed.
bool FixActivation(UINT msg, WPARAM& w, LPARAM& l) {
    switch (msg) {
        case WM_ACTIVATE:
            if (LOWORD(w) == WA_INACTIVE) {
                w = WA_ACTIVE;
                l = 0;
                return true;
            }
            return false;
        case WM_ACTIVATEAPP:
            if (w == FALSE) {
                w = TRUE;
                l = 0;
                return true;
            }
            return false;
        case WM_NCACTIVATE:
            if (w == FALSE) {
                w = TRUE;
                return true;
            }
            return false;
        default: return false;
    }
}

// The message a subclassed window's own procedure is handling, for each nested call on this thread.
struct InGame {
    HWND h;
    UINT msg;
    WPARAM w;
    LPARAM l;
    InGame* up;
    InGame(HWND h_, UINT m_, WPARAM w_, LPARAM l_);
    ~InGame();
};
thread_local InGame* t_in_game = nullptr;
InGame::InGame(HWND h_, UINT m_, WPARAM w_, LPARAM l_) : h(h_), msg(m_), w(w_), l(l_), up(t_in_game) { t_in_game = this; }
InGame::~InGame() { t_in_game = up; }

LRESULT CALLBACK SubclassProc(HWND h, UINT msg, WPARAM w, LPARAM l) {
    WNDPROC orig = reinterpret_cast<WNDPROC>(GetPropW(h, kProp));
    if (msg == WM_KILLFOCUS) {
        Bump(C_ACTIVATE_SWALLOWED);
        return 0;
    }
    if (FixActivation(msg, w, l)) Bump(C_ACTIVATE_SWALLOWED);
    const bool wide = IsWindowUnicode(h) != FALSE;
    // The game handed the very message it is handling on to "the procedure before mine", which is this one: calling the
    // game again would go round until the stack is full (Crusader Kings III did). What it wants is the default.
    // A call the game left without returning (a caught crash) lies below this one on the stack: it is over.
    char here_on_stack;
    while (t_in_game && reinterpret_cast<uintptr_t>(t_in_game) < reinterpret_cast<uintptr_t>(&here_on_stack)) t_in_game = t_in_game->up;
    for (InGame* c = t_in_game; c; c = c->up) {
        if (c->h == h && c->msg == msg && c->w == w && c->l == l)
            return wide ? DefWindowProcW(h, msg, w, l) : DefWindowProcA(h, msg, w, l);
    }
    if (!orig) return wide ? DefWindowProcW(h, msg, w, l) : DefWindowProcA(h, msg, w, l);
    InGame here(h, msg, w, l);
    LRESULT r = wide ? CallWindowProcW(orig, h, msg, w, l) : CallWindowProcA(orig, h, msg, w, l);
    if (msg == WM_NCDESTROY) RemovePropW(h, kProp);
    if (msg == WM_SETCURSOR && LOWORD(l) == HTCLIENT && KbmHidesRealPointer()) {
        KbmHideRealPointer();
        return TRUE;
    }
    return r;
}

void Subclass(HWND h) {
    if (!h || GetPropW(h, kProp)) return;
    LONG_PTR old = IsWindowUnicode(h) ? SetWindowLongPtrW(h, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(&SubclassProc))
                                      : SetWindowLongPtrA(h, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(&SubclassProc));
    if (!old) return;
    SetPropW(h, kProp, reinterpret_cast<HANDLE>(old));
    Bump(C_WINDOWS_SUBCLASSED);
    // Tell the game it is active even if the system never activated it (it was created behind another copy).
    PostMessageW(h, WM_ACTIVATEAPP, TRUE, 0);
    PostMessageW(h, WM_ACTIVATE, WA_ACTIVE, 0);
    PostMessageW(h, WM_SETFOCUS, 0, 0);
}

// A game that looks up or replaces its window's procedure must not meet SubclassProc: SDL, for one, finds a procedure
// that is not its own, puts its own back in front and calls the one it found for everything it does not handle. So the
// game reads and sets the procedure behind SubclassProc, which stays in front and goes on hiding a lost focus.
bool OursInFront(HWND h, bool wide, LONG_PTR now) {
    return now == reinterpret_cast<LONG_PTR>(&SubclassProc) && (IsWindowUnicode(h) != FALSE) == wide && GetPropW(h, kProp);
}

#ifdef _WIN64
#define CL_GETLONG_W GetWindowLongPtrW
#define CL_GETLONG_A GetWindowLongPtrA
#define CL_SETLONG_W SetWindowLongPtrW
#define CL_SETLONG_A SetWindowLongPtrA
using LongValue = LONG_PTR;
#else
#define CL_GETLONG_W GetWindowLongW
#define CL_GETLONG_A GetWindowLongA
#define CL_SETLONG_W SetWindowLongW
#define CL_SETLONG_A SetWindowLongA
using LongValue = LONG;
#endif

LongValue(WINAPI* o_GetLongW)(HWND, int) = nullptr;
LongValue(WINAPI* o_GetLongA)(HWND, int) = nullptr;
LongValue(WINAPI* o_SetLongW)(HWND, int, LongValue) = nullptr;
LongValue(WINAPI* o_SetLongA)(HWND, int, LongValue) = nullptr;

LongValue GetLong(HWND h, int i, bool wide) {
    LongValue r = wide ? o_GetLongW(h, i) : o_GetLongA(h, i);
    if (i != GWLP_WNDPROC || !OursInFront(h, wide, r)) return r;
    return static_cast<LongValue>(reinterpret_cast<LONG_PTR>(GetPropW(h, kProp)));
}
LongValue SetLong(HWND h, int i, LongValue v, bool wide) {
    if (i == GWLP_WNDPROC && v && v != static_cast<LongValue>(reinterpret_cast<LONG_PTR>(&SubclassProc)) && o_GetLongW && o_GetLongA &&
        OursInFront(h, wide, wide ? o_GetLongW(h, i) : o_GetLongA(h, i))) {
        LongValue old = static_cast<LongValue>(reinterpret_cast<LONG_PTR>(GetPropW(h, kProp)));
        if (SetPropW(h, kProp, reinterpret_cast<HANDLE>(static_cast<LONG_PTR>(v)))) return old;
    }
    return wide ? o_SetLongW(h, i, v) : o_SetLongA(h, i, v);
}
LongValue WINAPI d_GetLongW(HWND h, int i) { return GetLong(h, i, true); }
LongValue WINAPI d_GetLongA(HWND h, int i) { return GetLong(h, i, false); }
LongValue WINAPI d_SetLongW(HWND h, int i, LongValue v) { return SetLong(h, i, v, true); }
LongValue WINAPI d_SetLongA(HWND h, int i, LongValue v) { return SetLong(h, i, v, false); }

bool WantsSubclass(DWORD style, HWND parent, bool is_ime) {
    if (is_ime) return false;
    if (style & WS_CHILD) return false;
    if (parent == HWND_MESSAGE) return false;
    return true;
}

HWND WINAPI d_CreateWindowExW(DWORD ex, LPCWSTR cls, LPCWSTR title, DWORD style, int x, int y, int w, int h, HWND parent,
                              HMENU menu, HINSTANCE inst, LPVOID param) {
    HWND r = o_CreateWindowExW(ex, cls, title, style, x, y, w, h, parent, menu, inst, param);
    if (r && WantsSubclass(style, parent, IsSystemHelperClass(r))) Subclass(r);
    return r;
}
HWND WINAPI d_CreateWindowExA(DWORD ex, LPCSTR cls, LPCSTR title, DWORD style, int x, int y, int w, int h, HWND parent,
                              HMENU menu, HINSTANCE inst, LPVOID param) {
    HWND r = o_CreateWindowExA(ex, cls, title, style, x, y, w, h, parent, menu, inst, param);
    if (r && WantsSubclass(style, parent, IsSystemHelperClass(r))) Subclass(r);
    return r;
}

#define HK(mod, name) InstallHook(mod, #name, reinterpret_cast<void*>(&d_##name), reinterpret_cast<void**>(&o_##name))

}  // namespace

bool FocusFixPosted(MSG* m) {
    if (!g_cfg.focus) return false;
    if (FixActivation(m->message, m->wParam, m->lParam)) {
        Bump(C_ACTIVATE_SWALLOWED);
        return true;
    }
    return false;
}

void InstallFocus() {
    if (!g_cfg.focus) return;
    HMODULE u = GetModuleHandleW(L"user32.dll");
    if (!u) u = LoadLibraryW(L"user32.dll");
    HK(u, GetForegroundWindow);
    HK(u, GetActiveWindow);
    HK(u, GetFocus);
    HK(u, SetForegroundWindow);
#define CL_NAME2(x) #x
#define CL_NAME(x) CL_NAME2(x)
    InstallHook(u, CL_NAME(CL_GETLONG_W), reinterpret_cast<void*>(&d_GetLongW), reinterpret_cast<void**>(&o_GetLongW));
    InstallHook(u, CL_NAME(CL_GETLONG_A), reinterpret_cast<void*>(&d_GetLongA), reinterpret_cast<void**>(&o_GetLongA));
    InstallHook(u, CL_NAME(CL_SETLONG_W), reinterpret_cast<void*>(&d_SetLongW), reinterpret_cast<void**>(&o_SetLongW));
    InstallHook(u, CL_NAME(CL_SETLONG_A), reinterpret_cast<void*>(&d_SetLongA), reinterpret_cast<void**>(&o_SetLongA));
    HK(u, CreateWindowExW);
    HK(u, CreateWindowExA);
    g_features.focus = true;
}

}  // namespace cl
