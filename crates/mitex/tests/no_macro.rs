//! These outputs are from upstream 0.2.8 with its prebuilt command spec.
use mitex::convert_math_no_macro;

#[test]
fn prebuilt_math_without_expansion() {
    for (input, expected) in [
        (r"\smash{x}", "smash(x )"),
        (r"\mathscr{A}", "mathscr(A )"),
        (r"\left\lVert x\right\rVert", "lr(lVert  x rVert )"),
        (r"\langle x\rangle", "chevron.l  x chevron.r "),
        (r"a_\limits", "a _(limits())"),
        (r"__\limits", "zws_(zws_(limits()))"),
        (r"a_\over b", "a _(frac(, b ))"),
        (
            r"\begin{center}Hello\end{center}",
            "#align(center)[H e l l o ];",
        ),
        (
            r"\begin{pmatrix}x&2\\y&3\end{pmatrix}",
            "pmatrix(x zws ,2 zws ;y zws ,3 )",
        ),
        (r"x^2+\text{ dos }", "x ^(2 )+ #textmath[ dos ];"),
        (r"\frac{\sqrt{x}}{y}", "frac(mitexsqrt(x ),y )"),
        (r"\gtreqqless", "⪌ "),
    ] {
        assert_eq!(
            convert_math_no_macro(input, None).unwrap(),
            expected,
            "{input}"
        );
    }
}

#[cfg(feature = "text")]
#[test]
fn text_mode_handles_center() {
    assert_eq!(
        mitex::convert_text(r"\begin{center}Hello\end{center}", None).unwrap(),
        "#align(center)[Hello];"
    );
}
