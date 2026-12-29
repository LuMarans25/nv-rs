package org.nvrs.android;

/** One axis of a drag in the touch layout editor. Coordinates come from the native preview. */
final class TouchAlignment {
    private final int axis;
    private float guide = Float.NaN;

    TouchAlignment(int axis) {
        this.axis = axis;
    }

    float snap(float position, float unit, float[] groups, int count, int selected) {
        // A slightly wider release distance keeps the guide steady under a moving finger.
        if (Math.abs(position - guide) <= 6 * unit) return guide;
        guide = Float.NaN;
        float best = 4 * unit;
        for (int slot = 0; slot < count; slot++) {
            if (slot == selected) continue;
            float centre = groups[slot * 6 + axis];
            float distance = Math.abs(position - centre);
            if (distance <= best) {
                best = distance;
                guide = centre;
            }
        }
        return Float.isNaN(guide) ? position : guide;
    }

    boolean aligned(float actual) {
        // The native layout can clamp the control at an edge or around the console.
        return Math.abs(actual - guide) < 0.5f;
    }

    void clear() {
        guide = Float.NaN;
    }
}
