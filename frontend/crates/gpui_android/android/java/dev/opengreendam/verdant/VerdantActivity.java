package dev.opengreendam.verdant;

import android.app.Activity;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.Context;
import android.content.Intent;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.text.Editable;
import android.text.InputType;
import android.text.Selection;
import android.text.Spanned;
import android.text.SpannableStringBuilder;
import android.util.SparseArray;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

import java.util.ArrayList;

/**
 * Minimal NativeActivity subclass providing soft keyboard IME bridging,
 * keep-screen-on window flags, Storage Access Framework (SAF) file dialogs,
 * and deep-link URL forwarding for GPUI / Verdant on Android.
 */
public class VerdantActivity extends NativeActivity {
    private static final int REQUEST_KIND_OPEN_DOCUMENT = 1;
    private static final int REQUEST_KIND_CREATE_DOCUMENT = 2;

    private static final class PendingSafRequest {
        final long requestId;
        final int kind;

        PendingSafRequest(long requestId, int kind) {
            this.requestId = requestId;
            this.kind = kind;
        }
    }

    private VerdantInputView inputView;
    /** A field has the input. Without one the system must not open the keyboard by itself. */
    private boolean typing;
    private final Editable editable = new SpannableStringBuilder();
    private int imeInputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
    private int imeOptions =
            EditorInfo.IME_ACTION_DONE
                    | EditorInfo.IME_FLAG_NO_FULLSCREEN
                    | EditorInfo.IME_FLAG_NO_EXTRACT_UI;

    private int nextRequestCode = 0x5600;
    private final SparseArray<PendingSafRequest> pendingRequests = new SparseArray<>();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        inputView = new VerdantInputView(this);
        addContentView(inputView, new ViewGroup.LayoutParams(1, 1));
        useWholeScreen();
        dispatchIntentUrl(getIntent());
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            // A dialog or another app may have brought it back.
            hideStatusBar();
        }
    }

    /**
     * Draws to every edge of the screen and tells the editor what covers it. From Android 15 a
     * window always reaches under the bars, and the content rectangle of NativeActivity does not
     * tell of them.
     */
    private void useWholeScreen() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            WindowManager.LayoutParams attributes = getWindow().getAttributes();
            attributes.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
            getWindow().setAttributes(attributes);
            getWindow().setDecorFitsSystemWindows(false);
            getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
                reportInsets(insets);
                return view.onApplyWindowInsets(insets);
            });
        }
        hideStatusBar();
    }

    /** A swipe from the edge shows the bar for a moment. */
    @SuppressWarnings("deprecation")
    private void hideStatusBar() {
        View decor = getWindow().getDecorView();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            WindowInsetsController controller = decor.getWindowInsetsController();
            if (controller != null) {
                controller.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(WindowInsets.Type.statusBars());
            }
        } else {
            decor.setSystemUiVisibility(
                    decor.getSystemUiVisibility()
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        }
    }

    /** Called by the native side once it can hear of them. */
    public void requestInsets() {
        runOnUiThread(() -> getWindow().getDecorView().requestApplyInsets());
    }

    private static void reportInsets(WindowInsets insets) {
        Insets bars = insets.getInsets(
                WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
        int keyboard = insets.getInsets(WindowInsets.Type.ime()).bottom;
        try {
            nativeOnInsets(bars.left, bars.top, bars.right, bars.bottom, keyboard);
        } catch (UnsatisfiedLinkError ignored) {
            // The native side asks again when it is ready.
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        dispatchIntentUrl(intent);
    }

    private void dispatchIntentUrl(Intent intent) {
        if (intent == null) {
            return;
        }
        if (Intent.ACTION_VIEW.equals(intent.getAction())) {
            String url = intent.getDataString();
            if (url != null && !url.isEmpty()) {
                try {
                    nativeOnOpenUrl(url);
                } catch (UnsatisfiedLinkError ignored) {
                    // Native library may register callbacks once android_main starts.
                }
            }
        }
    }

    /** Toggles WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON on the UI thread. */
    public void setKeepScreenOn(final boolean keepOn) {
        runOnUiThread(() -> {
            if (keepOn) {
                getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            } else {
                getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            }
        });
    }

    /** Chooses the symbols of the status and navigation bar for what the window paints behind them. */
    @SuppressWarnings("deprecation")
    public void setDarkSystemBars(final boolean dark) {
        runOnUiThread(() -> {
            View decor = getWindow().getDecorView();
            int light = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            int flags = decor.getSystemUiVisibility();
            decor.setSystemUiVisibility(dark ? flags & ~light : flags | light);
        });
    }

    /** Requests that the Android soft keyboard be shown with an active InputConnection. */
    public void showSoftKeyboard() {
        runOnUiThread(() -> {
            if (inputView == null) {
                return;
            }
            typing = true;
            inputView.requestFocus();
            InputMethodManager imm =
                    (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
            if (imm != null) {
                imm.restartInput(inputView);
                imm.showSoftInput(inputView, InputMethodManager.SHOW_IMPLICIT);
            }
        });
    }

    /** Requests that the Android soft keyboard be hidden. */
    public void hideSoftKeyboard() {
        runOnUiThread(() -> {
            InputMethodManager imm =
                    (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
            if (imm != null) {
                View target = inputView != null ? inputView : getWindow().getDecorView();
                imm.hideSoftInputFromWindow(target.getWindowToken(), 0);
                if (typing && inputView != null) {
                    typing = false;
                    imm.restartInput(inputView);
                }
            }
        });
    }

    /** Updates EditorInfo inputType and imeOptions for future soft keyboard sessions. */
    public void updateImeEditorInfo(final int inputType, final int options) {
        runOnUiThread(() -> {
            this.imeInputType = inputType;
            this.imeOptions = options | EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI;
            if (inputView != null) {
                InputMethodManager imm =
                        (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
                if (imm != null && imm.isActive(inputView)) {
                    imm.restartInput(inputView);
                }
            }
        });
    }

    /** Synchronizes the mirror Editable and IMM selection/composing state. */
    public void updateTextInputState(
            final String text,
            final int selStart,
            final int selEnd,
            final int compStart,
            final int compEnd) {
        runOnUiThread(() -> {
            String safeText = text != null ? text : "";
            editable.replace(0, editable.length(), safeText);
            int len = editable.length();
            int s0 = Math.max(0, Math.min(selStart, len));
            int s1 = Math.max(0, Math.min(selEnd, len));
            Selection.setSelection(editable, s0, s1);
            if (compStart >= 0 && compEnd > compStart && compEnd <= len) {
                setComposingRegion(editable, compStart, compEnd);
            } else {
                BaseInputConnection.removeComposingSpans(editable);
            }
            if (inputView != null) {
                InputMethodManager imm =
                        (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
                if (imm != null) {
                    imm.updateSelection(inputView, s0, s1, compStart, compEnd);
                }
            }
        });
    }

    /**
     * Marks [start, end) as the IME composing region.
     *
     * <p>{@code BaseInputConnection.setComposingSpans(Spannable, int, int)} is an {@code @hide}
     * platform method, so it is not visible to the public SDK stub {@code android.jar}. The
     * supported equivalent is {@link BaseInputConnection#removeComposingSpans(Spannable)}
     * followed by one span flagged with {@link Spanned#SPAN_COMPOSING}.
     */
    private static void setComposingRegion(Editable target, int start, int end) {
        BaseInputConnection.removeComposingSpans(target);
        target.setSpan(
                new Object(), start, end, Spanned.SPAN_COMPOSING | Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
    }

    /** Launches Android SAF ACTION_OPEN_DOCUMENT picker. */
    public void openDocument(
            final long requestId, final String[] mimeTypes, final boolean allowMultiple) {
        runOnUiThread(() -> {
            int requestCode = allocateRequestCode(requestId, REQUEST_KIND_OPEN_DOCUMENT);
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            if (mimeTypes != null && mimeTypes.length == 1 && mimeTypes[0] != null) {
                intent.setType(mimeTypes[0]);
            } else {
                intent.setType("*/*");
                if (mimeTypes != null && mimeTypes.length > 0) {
                    intent.putExtra(Intent.EXTRA_MIME_TYPES, mimeTypes);
                }
            }
            intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, allowMultiple);
            intent.addFlags(
                    Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                            | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
            try {
                startActivityForResult(intent, requestCode);
            } catch (RuntimeException error) {
                pendingRequests.remove(requestCode);
                safeNativeSafPicked(requestId, new String[0]);
            }
        });
    }

    /** Launches Android SAF ACTION_CREATE_DOCUMENT save picker. */
    public void createDocument(
            final long requestId, final String defaultName, final String mimeType) {
        runOnUiThread(() -> {
            int requestCode = allocateRequestCode(requestId, REQUEST_KIND_CREATE_DOCUMENT);
            Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType(
                    (mimeType != null && !mimeType.isEmpty())
                            ? mimeType
                            : "application/octet-stream");
            if (defaultName != null && !defaultName.isEmpty()) {
                intent.putExtra(Intent.EXTRA_TITLE, defaultName);
            }
            intent.addFlags(
                    Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                            | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
            try {
                startActivityForResult(intent, requestCode);
            } catch (RuntimeException error) {
                pendingRequests.remove(requestCode);
                safeNativeSafCreated(requestId, null);
            }
        });
    }

    private int allocateRequestCode(long requestId, int kind) {
        int code = nextRequestCode++;
        if (nextRequestCode > 0x7FFF) {
            nextRequestCode = 0x5600;
        }
        pendingRequests.put(code, new PendingSafRequest(requestId, kind));
        return code;
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        PendingSafRequest request = pendingRequests.get(requestCode);
        if (request == null) {
            super.onActivityResult(requestCode, resultCode, data);
            return;
        }
        pendingRequests.remove(requestCode);

        if (request.kind == REQUEST_KIND_OPEN_DOCUMENT) {
            ArrayList<String> uris = new ArrayList<>();
            if (resultCode == Activity.RESULT_OK && data != null) {
                ClipData clip = data.getClipData();
                if (clip != null) {
                    for (int i = 0; i < clip.getItemCount(); i++) {
                        Uri uri = clip.getItemAt(i).getUri();
                        if (uri != null) {
                            takePersistablePermission(uri);
                            uris.add(uri.toString());
                        }
                    }
                } else if (data.getData() != null) {
                    Uri uri = data.getData();
                    takePersistablePermission(uri);
                    uris.add(uri.toString());
                }
            }
            safeNativeSafPicked(request.requestId, uris.toArray(new String[0]));
        } else if (request.kind == REQUEST_KIND_CREATE_DOCUMENT) {
            String uriString = null;
            if (resultCode == Activity.RESULT_OK && data != null && data.getData() != null) {
                Uri uri = data.getData();
                takePersistablePermission(uri);
                uriString = uri.toString();
            }
            safeNativeSafCreated(request.requestId, uriString);
        }
    }

    /** Keeps the access over a restart: with writing, or else for reading only. */
    private void takePersistablePermission(Uri uri) {
        final int read = Intent.FLAG_GRANT_READ_URI_PERMISSION;
        for (int flags : new int[] {read | Intent.FLAG_GRANT_WRITE_URI_PERMISSION, read}) {
            try {
                getContentResolver().takePersistableUriPermission(uri, flags);
                return;
            } catch (SecurityException ignored) {
                // Not every provider grants this.
            }
        }
    }

    private final class VerdantInputView extends View {
        VerdantInputView(Context context) {
            super(context);
            setFocusable(true);
            setFocusableInTouchMode(true);
            setClickable(false);
            setLongClickable(false);
            setAlpha(0f);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return typing;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo outAttrs) {
            if (!typing) {
                return null;
            }
            outAttrs.inputType = imeInputType;
            outAttrs.imeOptions = imeOptions;
            int selStart = Selection.getSelectionStart(editable);
            int selEnd = Selection.getSelectionEnd(editable);
            outAttrs.initialSelStart = Math.max(0, selStart);
            outAttrs.initialSelEnd = Math.max(0, selEnd);
            return new VerdantInputConnection(this, true);
        }
    }

    private final class VerdantInputConnection extends BaseInputConnection {
        VerdantInputConnection(View targetView, boolean fullEditor) {
            super(targetView, fullEditor);
        }

        @Override
        public Editable getEditable() {
            return editable;
        }

        @Override
        public boolean commitText(CharSequence text, int newCursorPosition) {
            boolean result = super.commitText(text, newCursorPosition);
            safeNativeCommitText(text != null ? text.toString() : "");
            return result;
        }

        @Override
        public boolean setComposingText(CharSequence text, int newCursorPosition) {
            boolean result = super.setComposingText(text, newCursorPosition);
            safeNativeSetComposingText(text != null ? text.toString() : "", newCursorPosition);
            return result;
        }

        @Override
        public boolean setComposingRegion(int start, int end) {
            boolean result = super.setComposingRegion(start, end);
            safeNativeSetComposingRegion(start, end);
            return result;
        }

        @Override
        public boolean finishComposingText() {
            boolean result = super.finishComposingText();
            safeNativeFinishComposingText();
            return result;
        }

        @Override
        public boolean deleteSurroundingText(int beforeLength, int afterLength) {
            boolean result = super.deleteSurroundingText(beforeLength, afterLength);
            safeNativeDeleteSurroundingText(beforeLength, afterLength);
            return result;
        }

        @Override
        public boolean performEditorAction(int editorAction) {
            safeNativeEditorAction(editorAction);
            return true;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            if (event != null) {
                safeNativeKeyEvent(
                        event.getAction(),
                        event.getKeyCode(),
                        event.getMetaState(),
                        event.getUnicodeChar());
                return true;
            }
            return super.sendKeyEvent(event);
        }
    }

    private static void safeNativeCommitText(String text) {
        try {
            nativeOnImeCommitText(text);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeSetComposingText(String text, int newCursorPosition) {
        try {
            nativeOnImeSetComposingText(text, newCursorPosition);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeSetComposingRegion(int start, int end) {
        try {
            nativeOnImeSetComposingRegion(start, end);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeFinishComposingText() {
        try {
            nativeOnImeFinishComposingText();
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeDeleteSurroundingText(int beforeLength, int afterLength) {
        try {
            nativeOnImeDeleteSurroundingText(beforeLength, afterLength);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeEditorAction(int actionCode) {
        try {
            nativeOnImeEditorAction(actionCode);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeKeyEvent(
            int action, int keyCode, int metaState, int unicodeChar) {
        try {
            nativeOnImeKeyEvent(action, keyCode, metaState, unicodeChar);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeSafPicked(long requestId, String[] uris) {
        try {
            nativeOnSafDocumentPicked(requestId, uris);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static void safeNativeSafCreated(long requestId, String uri) {
        try {
            nativeOnSafDocumentCreated(requestId, uri);
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static native void nativeOnImeCommitText(String text);
    private static native void nativeOnImeSetComposingText(String text, int newCursorPosition);
    private static native void nativeOnImeSetComposingRegion(int start, int end);
    private static native void nativeOnImeFinishComposingText();
    private static native void nativeOnImeDeleteSurroundingText(int beforeLength, int afterLength);
    private static native void nativeOnImeEditorAction(int actionCode);
    private static native void nativeOnImeKeyEvent(int action, int keyCode, int metaState, int unicodeChar);
    private static native void nativeOnSafDocumentPicked(long requestId, String[] uris);
    private static native void nativeOnSafDocumentCreated(long requestId, String uri);
    private static native void nativeOnOpenUrl(String url);
    private static native void nativeOnInsets(int left, int top, int right, int bottom, int keyboard);
}
