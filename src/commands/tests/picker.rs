use super::*;

#[test]
fn the_picker_starts_at_two_by_two_like_typing_mat() {
    assert_eq!(MatrixPicker::default(), MatrixPicker { rows: 2, cols: 2 });
}

#[test]
fn the_picker_follows_the_pointer_and_stays_in_range() {
    let mut picker = MatrixPicker::default();
    picker.hover(2, 4);
    assert_eq!(picker, MatrixPicker { rows: 3, cols: 5 });
    picker.hover(99, 99);
    assert_eq!(
        (picker.rows, picker.cols),
        (MatrixPicker::MAX, MatrixPicker::MAX)
    );
}

#[test]
fn the_picker_keys_resize_insert_and_cancel() {
    let mut picker = MatrixPicker::default();
    assert_eq!(picker.key("right"), PickerOutcome::Stay);
    assert_eq!(picker.key("down"), PickerOutcome::Stay);
    assert_eq!(
        picker.key("enter"),
        PickerOutcome::Insert { rows: 3, cols: 3 }
    );
    for _ in 0..10 {
        picker.key("up");
        picker.key("left");
    }
    assert_eq!((picker.rows, picker.cols), (1, 1), "never below one");
    for _ in 0..20 {
        picker.key("down");
        picker.key("right");
    }
    assert_eq!(
        (picker.rows, picker.cols),
        (MatrixPicker::MAX, MatrixPicker::MAX)
    );
    assert_eq!(picker.key("x"), PickerOutcome::Stay);
    assert_eq!(picker.key("escape"), PickerOutcome::Close);
}
