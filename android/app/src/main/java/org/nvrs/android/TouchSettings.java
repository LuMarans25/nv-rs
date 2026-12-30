package org.nvrs.android;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Portable touch settings. Only validated numeric values cross into the game process. */
final class TouchSettings {
    // Same order as geometry::Layout. Empty entries retain the preset's edge anchors.
    static final String[] CONTROLS = {"Move", "Look", "A", "B", "X", "Y", "D-pad",
            "LB", "RB", "LT", "RT", "L3", "R3", "Back", "Start"};
    static final int MAX_KEYS = 12, DEFAULT_GAIN = 100, DEFAULT_DEAD = 24, DEFAULT_OPACITY = 100;

    static final class Key {
        final int code;
        final String name;
        Key(int code, String name) {
            this.code = code;
            this.name = name;
        }
    }

    // Same order and DirectInput scan codes as d3d9-wgpu's touch_pad/keys.rs.
    static final Key[] KEYS = {
        new Key(30, "A"), new Key(48, "B"), new Key(46, "C"), new Key(32, "D"),
        new Key(18, "E"), new Key(33, "F"), new Key(34, "G"), new Key(35, "H"),
        new Key(23, "I"), new Key(36, "J"), new Key(37, "K"), new Key(38, "L"),
        new Key(50, "M"), new Key(49, "N"), new Key(24, "O"), new Key(25, "P"),
        new Key(16, "Q"), new Key(19, "R"), new Key(31, "S"), new Key(20, "T"),
        new Key(22, "U"), new Key(47, "V"), new Key(17, "W"), new Key(45, "X"),
        new Key(21, "Y"), new Key(44, "Z"),
        new Key(11, "0"), new Key(2, "1"), new Key(3, "2"), new Key(4, "3"), new Key(5, "4"),
        new Key(6, "5"), new Key(7, "6"), new Key(8, "7"), new Key(9, "8"), new Key(10, "9"),
        new Key(59, "F1"), new Key(60, "F2"), new Key(61, "F3"), new Key(62, "F4"),
        new Key(63, "F5"), new Key(64, "F6"), new Key(65, "F7"), new Key(66, "F8"),
        new Key(67, "F9"), new Key(68, "F10"), new Key(87, "F11"), new Key(88, "F12"),
        new Key(1, "Escape"), new Key(15, "Tab"), new Key(57, "Space"), new Key(28, "Enter"),
        new Key(14, "Backspace"), new Key(210, "Insert"), new Key(211, "Delete"),
        new Key(199, "Home"), new Key(207, "End"), new Key(201, "Page Up"), new Key(209, "Page Down"),
        new Key(200, "Up"), new Key(208, "Down"), new Key(203, "Left"), new Key(205, "Right"),
        new Key(29, "Left Ctrl"), new Key(42, "Left Shift"), new Key(56, "Left Alt"),
        new Key(12, "-"), new Key(13, "="), new Key(26, "["), new Key(27, "]"),
        new Key(43, "\\"), new Key(39, ";"), new Key(40, "'"), new Key(51, ","),
        new Key(52, "."), new Key(53, "/"), new Key(41, "`"),
    };

    static Key key(int code) {
        for (Key key : KEYS) if (key.code == code) return key;
        return null;
    }

    static String keyName(int code) {
        Key key = key(code);
        return key == null ? "Key " + code : key.name;
    }

    static int keyCode(String entry) {
        try { return Integer.parseInt(entry.substring(entry.lastIndexOf(',') + 1)); }
        catch (RuntimeException ignored) { return 0; }
    }
    static final TouchSettings DEFAULT = new TouchSettings("", DEFAULT_GAIN, DEFAULT_GAIN, DEFAULT_DEAD,
            true, DEFAULT_OPACITY, Gyro.DEFAULT);

    static final class Gyro {
        static final int AIM = 0, ALWAYS = 1, LOOK = 2;
        static final int DEFAULT_X = 200, DEFAULT_Y = 150, MAX_GAIN = 500;

        // Equal-width quarters, with enough steps to preserve every saved percentage.
        private static final int[] GAINS = {25, 50, 100, 225, MAX_GAIN};
        private static final int QUARTER = MAX_GAIN - 225;
        static final int SLIDER_MAX = 4 * QUARTER;

        static int gainAt(int position) {
            int i = Math.min(position / QUARTER, 3);
            float fraction = (position - i * QUARTER) / (float) QUARTER;
            return GAINS[i] + Math.round(fraction * (GAINS[i + 1] - GAINS[i]));
        }

        static int positionFor(int gain) {
            int i = 0;
            while (gain > GAINS[i + 1]) i++;
            float fraction = (gain - GAINS[i]) / (float) (GAINS[i + 1] - GAINS[i]);
            return i * QUARTER + Math.round(fraction * QUARTER);
        }
        static final Gyro DEFAULT = new Gyro(false, DEFAULT_X, DEFAULT_Y, AIM, false, false);

        final boolean enabled, invertX, invertY;
        final int horizontal, vertical, mode;

        Gyro(boolean enabled, int x, int y, int mode, boolean invertX, boolean invertY) {
            this.enabled = enabled;
            horizontal = x >= 25 && x <= MAX_GAIN ? x : DEFAULT_X;
            vertical = y >= 25 && y <= MAX_GAIN ? y : DEFAULT_Y;
            this.mode = mode == ALWAYS || mode == LOOK ? mode : AIM;
            this.invertX = invertX;
            this.invertY = invertY;
        }

        static final int OFF = 0, HOLD_LT = 1, ALWAYS_ON = 2, HOLD_LOOK = 3;

        int choice() { return enabled ? mode + 1 : OFF; }
        Gyro withChoice(int value) {
            if (value == OFF) return withEnabled(false);
            return new Gyro(true, horizontal, vertical, value - 1, invertX, invertY);
        }
        Gyro withEnabled(boolean on) { return new Gyro(on, horizontal, vertical, mode, invertX, invertY); }
        Gyro withGains(int x, int y) { return new Gyro(enabled, x, y, mode, invertX, invertY); }
        Gyro withInversion(boolean x, boolean y) { return new Gyro(enabled, horizontal, vertical, mode, x, y); }

        String tuning() {
            return (enabled ? 1 : 0) + "," + horizontal + "," + vertical + "," + mode + ","
                    + (invertX ? 1 : 0) + "," + (invertY ? 1 : 0);
        }
    }

    final String layout;
    final int horizontal, vertical, deadZone, opacity;
    final boolean menuTaps;
    final Gyro gyro;

    TouchSettings(String layout, int horizontal, int vertical, int deadZone, boolean menuTaps, int opacity, Gyro gyro) {
        String[] parts = layout.split(";", -1);
        String[] entries = new String[CONTROLS.length];
        for (int i = 0; i < entries.length; i++) {
            entries[i] = i < parts.length && valid(parts[i]) ? parts[i] : "";
        }
        List<String> keys = new ArrayList<>();
        for (int i = CONTROLS.length; i < parts.length && keys.size() < MAX_KEYS; i++) {
            if (validKey(parts[i])) keys.add(parts[i]);
        }
        StringBuilder normalized = new StringBuilder(String.join(";", entries));
        for (String key : keys) normalized.append(';').append(key);
        this.layout = normalized.toString();
        this.horizontal = gain(horizontal);
        this.vertical = gain(vertical);
        this.deadZone = deadZone >= 0 && deadZone <= 50 ? deadZone : DEFAULT_DEAD;
        this.menuTaps = menuTaps;
        this.opacity = opacity >= 0 && opacity <= 100 ? opacity : DEFAULT_OPACITY;
        this.gyro = gyro;
    }

    private static int gain(int value) {
        return value >= 25 && value <= 250 ? value : DEFAULT_GAIN;
    }

    TouchSettings withGyro(Gyro settings) {
        return new TouchSettings(layout, horizontal, vertical, deadZone, menuTaps, opacity, settings);
    }

    static boolean valid(String entry) {
        if (entry == null || entry.isEmpty() || entry.length() > 64 || !entry.matches("[0-9.eE+,-]+")) return false;
        String[] xyz = entry.split(",", -1);
        return xyz.length == 3 && placement(xyz);
    }

    static boolean validKey(String entry) {
        if (entry == null || entry.isEmpty() || entry.length() > 64 || !entry.matches("[0-9.eE+,-]+")) return false;
        String[] fields = entry.split(",", -1);
        if (fields.length != 4 || !placement(fields)) return false;
        try {
            int code = Integer.parseInt(fields[3]);
            return code >= 0 && code <= 255;
        } catch (NumberFormatException ignored) { return false; }
    }

    private static boolean placement(String[] fields) {
        try {
            float x = Float.parseFloat(fields[0]), y = Float.parseFloat(fields[1]), scale = Float.parseFloat(fields[2]);
            return x >= 0 && x <= 1 && y >= 0 && y <= 1 && scale >= 0.6f && scale <= 1.8f;
        } catch (NumberFormatException ignored) { return false; }
    }

    static TouchSettings decode(byte[] bytes) {
        Map<String, String> values = new HashMap<>();
        boolean touch = false;
        for (String line : new String(bytes, StandardCharsets.UTF_8).split("\r?\n")) {
            if (line.startsWith("\ufeff")) line = line.substring(1);
            line = line.trim();
            if (line.startsWith("[")) touch = line.equals("[Touch]");
            int equals = line.indexOf('=');
            if (touch && equals > 0) values.put(line.substring(0, equals).trim(), line.substring(equals + 1).trim());
        }
        String[] entries = new String[CONTROLS.length];
        for (int i = 0; i < entries.length; i++) {
            String entry = values.getOrDefault(CONTROLS[i], "");
            entries[i] = entry.contains(";") ? "" : entry;
        }
        int x = number(values, "GyroX"), y = number(values, "GyroY");
        // Upgrade the original 100/100 preset, but keep custom gains. Once GyroMode
        // is saved, 100/100 is an explicit choice and must round-trip unchanged.
        if (!values.containsKey("GyroMode") && x == 100 && y == 100) {
            x = Gyro.DEFAULT_X;
            y = Gyro.DEFAULT_Y;
        }
        Gyro gyro = new Gyro("1".equals(values.get("Gyro")), x, y, number(values, "GyroMode"),
                "1".equals(values.get("GyroInvertX")), "1".equals(values.get("GyroInvertY")));
        String layout = String.join(";", entries);
        String keys = values.getOrDefault("Keys", "");
        if (!keys.isEmpty()) layout += ";" + keys;
        return new TouchSettings(layout, number(values, "SwipeX"), number(values, "SwipeY"),
                number(values, "MoveDeadZone"), !"0".equals(values.get("MenuTaps")), number(values, "Opacity"), gyro);
    }

    private static int number(Map<String, String> values, String key) {
        try { return Integer.parseInt(values.getOrDefault(key, "-1")); }
        catch (NumberFormatException ignored) { return -1; }
    }

    byte[] encode() {
        StringBuilder text = new StringBuilder("[Touch]\n");
        text.append("MenuTaps=").append(menuTaps ? 1 : 0).append('\n');
        text.append("Opacity=").append(opacity).append('\n');
        text.append("SwipeX=").append(horizontal).append('\n');
        text.append("SwipeY=").append(vertical).append('\n');
        text.append("MoveDeadZone=").append(deadZone).append('\n');
        text.append("Gyro=").append(gyro.enabled ? 1 : 0).append('\n');
        text.append("GyroX=").append(gyro.horizontal).append('\n');
        text.append("GyroY=").append(gyro.vertical).append('\n');
        text.append("; Activation: 0 = hold LT, 1 = always, 2 = hold Look.\n");
        text.append("GyroMode=").append(gyro.mode).append('\n');
        text.append("GyroInvertX=").append(gyro.invertX ? 1 : 0).append('\n');
        text.append("GyroInvertY=").append(gyro.invertY ? 1 : 0).append('\n');
        text.append("; Centre X, centre Y, scale. Leave blank for the preset.\n");
        String[] entries = layout.split(";", -1);
        for (int i = 0; i < CONTROLS.length; i++) {
            text.append(CONTROLS[i]).append('=').append(i < entries.length ? entries[i] : "").append('\n');
        }
        if (entries.length > CONTROLS.length) {
            text.append("; Custom key buttons: x, y, scale, DirectInput key code.\n");
            StringBuilder keys = new StringBuilder();
            for (int i = CONTROLS.length; i < entries.length; i++) {
                if (entries[i].isEmpty()) continue;
                if (keys.length() > 0) keys.append(';');
                keys.append(entries[i]);
            }
            if (keys.length() > 0) text.append("Keys=").append(keys).append('\n');
        }
        return text.toString().getBytes(StandardCharsets.UTF_8);
    }
}
