package org.nvrs.android;

import java.util.ArrayList;
import java.util.List;
import java.util.NavigableSet;
import java.util.TreeSet;

/** Session-only console history and completion of the first command, never its arguments. */
final class ConsoleSuggestions {
    private static final int LIMIT = 16;
    private static final String[] COMMON = {"player.", "tgm", "tcl", "coc", "help", "tfc", "tm"};
    private static final String[] PLAYER = {"AddItem", "EquipItem", "AddPerk", "SetAV", "GetAV",
            "RemoveItem", "RemovePerk", "ModAV", "PlaceAtMe"};
    private final NavigableSet<String> commands = new TreeSet<>(String.CASE_INSENSITIVE_ORDER);
    private final NavigableSet<String> references = new TreeSet<>(String.CASE_INSENSITIVE_ORDER);
    private final List<String> history = new ArrayList<>();

    ConsoleSuggestions(String catalog) {
        commands.add("player.");
        // Native records include long names and aliases. A dot means needs-reference.
        for (String entry : catalog.split("\n")) {
            boolean reference = entry.startsWith(".");
            String name = reference ? entry.substring(1) : entry;
            if (name.isEmpty()) continue;
            commands.add(name);
            if (reference) references.add(name);
        }
    }

    boolean hasHistory() { return !history.isEmpty(); }

    void remember(String line) {
        history.remove(line);
        history.add(0, line);
        if (history.size() > LIMIT) history.remove(LIMIT);
    }

    static final class Suggestion {
        final String label, line;
        final int cursor;

        Suggestion(String label, String line, int cursor) {
            this.label = label;
            this.line = line;
            this.cursor = cursor;
        }
    }

    // Match ScriptCompiler's word separators (005b1b60).
    private static boolean separator(char c) {
        return c == ' ' || c == ',' || c == '\t';
    }

    List<Suggestion> suggest(String line, int cursor, int maxLength) {
        List<Suggestion> results = new ArrayList<>();
        if (line.isEmpty() && !history.isEmpty()) {
            for (String recent : history) results.add(new Suggestion(recent, recent, recent.length()));
            return results;
        }
        int start = 0;
        while (start < line.length() && separator(line.charAt(start))) start++;
        boolean player = line.regionMatches(true, start, "player.", 0, 7);
        if (player) start += 7;
        int end = start;
        while (end < line.length() && !separator(line.charAt(end))) end++;
        if (cursor < start || cursor > end) return results;
        String prefix = line.substring(start, cursor);
        NavigableSet<String> names = player ? references : commands;
        List<String> matches = new ArrayList<>();
        for (String favorite : player ? PLAYER : COMMON) {
            if (favorite.regionMatches(true, 0, prefix, 0, prefix.length()) && names.contains(favorite)) {
                matches.add(names.ceiling(favorite));
            }
        }
        for (String name : names.tailSet(prefix, true)) {
            if (matches.size() >= LIMIT || !name.regionMatches(true, 0, prefix, 0, prefix.length())) break;
            if (!matches.contains(name)) matches.add(name);
        }
        for (String name : matches) {
            String completed = line.substring(0, start) + name + line.substring(end);
            if (!completed.equals(line) && completed.length() <= maxLength) {
                results.add(new Suggestion(name, completed, start + name.length()));
            }
        }
        return results;
    }
}
