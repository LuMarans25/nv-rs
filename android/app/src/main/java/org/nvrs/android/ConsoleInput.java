package org.nvrs.android;

import android.app.Activity;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.inputmethod.InputMethodManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.util.List;

/** A console field and its horizontally scrollable row of completions. */
final class ConsoleInput extends EditText {
    final HorizontalScrollView bar;
    private final Activity activity;
    private final LinearLayout options;
    private final TextView caption;
    private final ConsoleSuggestions suggestions;
    private final int maxLength;
    private final Runnable update = this::refresh;

    ConsoleInput(Activity activity, ConsoleSuggestions suggestions, int maxLength) {
        super(activity);
        this.activity = activity;
        this.suggestions = suggestions;
        this.maxLength = maxLength;
        bar = new HorizontalScrollView(activity);
        bar.setHorizontalScrollBarEnabled(false);
        options = new LinearLayout(activity);
        options.setGravity(Gravity.CENTER_VERTICAL);
        bar.addView(options);
        caption = new TextView(activity);
        caption.setTextColor(Page.AMBER_DIM);
        caption.setTypeface(Page.condensedTypeface(true));
        caption.setTextSize(13);
        options.addView(caption);
    }

    @Override protected void onTextChanged(CharSequence text, int start, int before, int count) {
        super.onTextChanged(text, start, before, count);
        changed();
    }

    @Override protected void onSelectionChanged(int start, int end) {
        super.onSelectionChanged(start, end);
        changed();
    }

    private void changed() {
        // Coalesce the text and cursor callbacks from a single IME edit.
        if (!isAttachedToWindow()) return;
        removeCallbacks(update);
        post(update);
    }

    @Override protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        changed();
    }

    @Override protected void onDetachedFromWindow() {
        removeCallbacks(update);
        super.onDetachedFromWindow();
    }

    private void refresh() {
        if (getSelectionStart() != getSelectionEnd()) {
            bar.setVisibility(GONE);
            return;
        }
        String line = getText().toString();
        List<ConsoleSuggestions.Suggestion> matches = suggestions.suggest(line, getSelectionEnd(), maxLength);
        bar.setVisibility(matches.isEmpty() ? GONE : VISIBLE);
        if (matches.isEmpty()) return;
        caption.setText(line.isEmpty() && suggestions.hasHistory() ? "Recent" : "Commands");
        // Reuse styled buttons while typing rather than rebuilding the row on each key.
        while (options.getChildCount() <= matches.size()) addOption();
        for (int i = 1; i < options.getChildCount(); i++) {
            Button button = (Button) options.getChildAt(i);
            if (i > matches.size()) {
                button.setVisibility(GONE);
            } else {
                ConsoleSuggestions.Suggestion match = matches.get(i - 1);
                button.setVisibility(VISIBLE);
                button.setText(match.label);
                button.setTag(match);
            }
        }
        bar.scrollTo(0, 0);
    }

    private void addOption() {
        Button button = new Button(activity);
        Page.styleButton(activity, button, false);
        button.setTypeface(Page.monoTypeface(false));
        button.setTextSize(13);
        button.setSingleLine(true);
        button.setEllipsize(TextUtils.TruncateAt.END);
        button.setMaxWidth(Page.dp(activity, 300));
        button.setOnClickListener(v -> {
            ConsoleSuggestions.Suggestion match = (ConsoleSuggestions.Suggestion) v.getTag();
            setText(match.line);
            setSelection(match.cursor);
            requestFocus();
            activity.getSystemService(InputMethodManager.class).showSoftInput(this, InputMethodManager.SHOW_IMPLICIT);
        });
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-2, Page.dp(activity, 44));
        lp.setMarginStart(Page.dp(activity, 6));
        options.addView(button, lp);
    }
}
