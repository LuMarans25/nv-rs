package org.nvrs.android;

/** Host checks for drag snapping, using the editor preview's six floats per control. */
public final class TouchAlignmentTest {
    public static void main(String[] args) {
        float[] groups = {
            100, 200, 19, 14, 10, 1,
            101,  50, 19, 14, 10, 1, // dragged control
            106,  80, 19, 14, 10, 1,
            120,  60, 19, 14, 10, 1  // outside the active slots
        };
        TouchAlignment x = new TouchAlignment(0), y = new TouchAlignment(1);
        // Ignore the control itself; the nearest row and column can come from different controls.
        check(x.snap(101, 1, groups, 3, 1) == 100);
        check(y.snap(78, 1, groups, 3, 1) == 80);
        check(x.aligned(100.001f) && y.aligned(80));
        check(!y.aligned(72)); // native placement clamped away from the guide
        check(y.snap(85, 1, groups, 3, 1) == 80);
        check(y.snap(87, 1, groups, 3, 1) == 87 && !y.aligned(87));
        check(x.aligned(100));
        x.clear();
        check(!x.aligned(100) && x.snap(104, 1, groups, 3, 1) == 106);
        check(x.snap(121, 1, groups, 3, 1) == 121);
        check(y.snap(193, 1, groups, 3, 1) == 193);
        check(y.snap(193, 2, groups, 3, 1) == 200);
        System.out.println("Touch alignment checks passed");
    }

    private static void check(boolean ok) {
        if (!ok) throw new AssertionError();
    }
}
