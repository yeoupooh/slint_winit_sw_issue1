# Slint App Bug Report

## Reproduction Steps

1. Run the app using `cargo run` on Windows.
2. Minimize the app by clicking the minimize button on the window.
3. Restore the app by clicking its icon on the taskbar.
4. Hover the mouse over the **"Click Me"** button (do not click).
5. Move the window.
6. **Observe**: the window area does not update, but the button is updated.

## Additional Notes

- The issue persists until the window size is changed.

## Reproduction Video

![](slint_winit_software_issue.gif)