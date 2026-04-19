use crate::providers::Mood;

// Shiba art frames adapted from cmang's work:
// https://gist.github.com/cpdean/5bcc526fe7f1e64cf766?permalink_comment_id=3969426#gistcomment-3969426
const IDLE_FRAMES: &[&str] = &[
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;;
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                  ;i.
                   M$L                    .;i.
                   M$Y;                .;iii;;.
                  ;$YY$i._           .iiii;;;;;
                 .iiiYYYYYYiiiii;;;;i;iii;; ;;;
               .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
            .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
          .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;;
         :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
         Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
      `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
    .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
     ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
      MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
     :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
      iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
      `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
       :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
        :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
         `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
          YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
         :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;o
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiio;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
];

const THINKING_FRAMES: &[&str] = &[
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;?
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;;
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiii?;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                  ;i.
                   M$L                    .;i.
                   M$Y;                .;iii;;.
                  ;$YY$i._           .iiii;;;;;
                 .iiiYYYYYYiiiii;;;;i;iii;; ;;;
               .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
            .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
          .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;?
         :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
         Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
      `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
    .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
     ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
      MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
     :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
      iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
      `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
       :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
        :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
         `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
          YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
         :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
];

const RESPONDING_FRAMES: &[&str] = &[
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;!
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;~
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                  ;i.
                   M$L                    .;i.
                   M$Y;                .;iii;;.
                  ;$YY$i._           .iiii;;;;;
                 .iiiYYYYYYiiiii;;;;i;iii;; ;;;
               .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
            .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
          .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;o
         :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
         Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
      `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
    .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
     ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
      MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
     :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
      iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
      `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
       :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
        :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
         `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
          YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
         :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
];

const CONFUSED_FRAMES: &[&str] = &[
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;?
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii?
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;_
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                  ;i.
                   M$L                    .;i.
                   M$Y;                .;iii;;.
                  ;$YY$i._           .iiii;;;;;
                 .iiiYYYYYYiiiii;;;;i;iii;; ;;;
               .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
            .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
          .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;?
         :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
         Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiY?.
      `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
    .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
     ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
      MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
     :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
      iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
      `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
       :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
        :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
         `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
          YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
         :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
];

const SMUG_FRAMES: &[&str] = &[
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;;
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiYY.
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMY`
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                 ;i.
                  M$L                    .;i.
                  M$Y;                .;iii;;.
                 ;$YY$i._           .iiii;;;;;
                .iiiYYYYYYiiiii;;;;i;iii;; ;;;
              .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
           .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
         .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;;
        :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
        Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiY`
     `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
   .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
    ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
     MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
    :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
     iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
     `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
      :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
       :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
        `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
         YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
        :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
    r#"
                  ;i.
                   M$L                    .;i.
                   M$Y;                .;iii;;.
                  ;$YY$i._           .iiii;;;;;
                 .iiiYYYYYYiiiii;;;;i;iii;; ;;;
               .;iYYYYYYiiiiiiYYYiiiiiii;;  ;;;
            .YYYY$$$$YYYYYYYYYYYYYYYYiii;; ;;;;
          .YYY$$$$$$YYYYYY$$$$iiiY$$$$$$$ii;;;;
         :YYYF`,  TYYYYY$$$$$YYYYYYYi$$$$$iiiii;
         Y$MM: \  :YYYY$$P"````"T$YYMMMMMMMMiiY`
      `.;$$M$$b.,dYY$$Yi; .(     .YYMMM$$$MMMMYY
    .._$MMMMM$!YYYYYYYYYi;.`"  .;iiMMM$MMMMMMMYY
     ._$MMMP` ```""4$$$$$iiiiiiii$MMMMMMMMMMMMMY;
      MMMM$:       :$$$$$$$MMMMMMMMMMM$$MMMMMMMYYL
     :MMMM$$.    .;PPb$$$$MMMMMMMMMM$$$$MMMMMMiYYU:
      iMM$$;;: ;;;;i$$$$$$$MMMMM$$$$MMMMMMMMMMYYYYY
      `$$$$i .. ``:iiii!*"``.$$$$$$$$$MMMMMMM$YiYYY
       :Y$$iii;;;.. ` ..;;i$$$$$$$$$MMMMMM$$YYYYiYY:
        :$$$$$iiiiiii$$$$$$$$$$$MMMMMMMMMMYYYYiiYYYY.
         `$$$$$$$$$$$$$$$$$$$$MMMMMMMM$YYYYYiiiYYYYYY
          YY$$$$$$$$$$$$$$$$MMMMMMM$$YYYiiiiiiYYYYYYY
         :YYYYYY$$$$$$$$$$$$$$$$$$YYYYYYYiiiiYYYYYYi'
    "#,
];

pub struct ShibaArt;

impl ShibaArt {
    pub fn frames_for(mood: &Mood) -> &'static [&'static str] {
        match mood {
            Mood::Idle => IDLE_FRAMES,
            Mood::Thinking => THINKING_FRAMES,
            Mood::Responding => RESPONDING_FRAMES,
            Mood::Confused => CONFUSED_FRAMES,
            Mood::Smug => SMUG_FRAMES,
        }
    }

    pub fn frame_at(mood: &Mood, tick: u64) -> &'static str {
        let frames = Self::frames_for(mood);
        frames[(tick as usize) % frames.len()]
    }

    pub fn render_frame(mood: &Mood, tick: u64, width: u16, height: u16) -> String {
        let frame = Self::frame_at(mood, tick);
        let lines = animate_features(visible_lines(frame), mood, tick);
        let art_width = lines.iter().map(|line| line.len()).max().unwrap_or(0);
        let art_height = lines.len();
        let motion = motion_profile(mood, tick, art_height);
        let min_offset = motion.line_offsets.iter().copied().min().unwrap_or(0);
        let max_offset = motion.line_offsets.iter().copied().max().unwrap_or(0);
        let animated_width = art_width + max_offset.saturating_sub(min_offset) as usize;

        let width = width as usize;
        let height = height as usize;
        let base_left = width.saturating_sub(animated_width) / 2;
        let base_top = height.saturating_sub(art_height) / 2;
        let left = (base_left + motion.sway as usize).min(width.saturating_sub(animated_width));
        let top = (base_top + motion.bob as usize).min(height.saturating_sub(art_height));

        let mut rendered = String::new();
        for _ in 0..top {
            rendered.push('\n');
        }
        for (idx, line) in lines.iter().enumerate() {
            let line_left = left + motion.line_offsets[idx].saturating_sub(min_offset) as usize;
            rendered.push_str(&" ".repeat(line_left));
            rendered.push_str(line);
            if idx + 1 < lines.len() {
                rendered.push('\n');
            }
        }
        rendered
    }
}

fn visible_lines(frame: &str) -> Vec<&str> {
    frame.lines().filter(|line| !line.trim().is_empty()).collect()
}

fn animate_features(lines: Vec<&str>, mood: &Mood, tick: u64) -> Vec<String> {
    let phase = (tick % 8) as usize;
    let expression = expression_profile(mood, phase);
    let mut animated: Vec<String> = lines.into_iter().map(str::to_string).collect();

    if let Some(line) = animated.get_mut(9) {
        replace_first(line, "\"````\"", expression.eyes);
    }
    if let Some(line) = animated.get_mut(10) {
        replace_first(line, ".(     .", expression.snout);
    }
    if let Some(line) = animated.get_mut(11) {
        replace_first(line, ";.`\"  .;", expression.mouth);
    }
    if let Some(line) = animated.get_mut(12) {
        replace_first(line, "```\"\"4", expression.chin);
    }

    animated
}

struct ExpressionProfile {
    eyes: &'static str,
    snout: &'static str,
    mouth: &'static str,
    chin: &'static str,
}

fn expression_profile(mood: &Mood, phase: usize) -> ExpressionProfile {
    match mood {
        Mood::Idle => match phase {
            2 | 6 => ExpressionProfile {
                eyes: "\"----\"",
                snout: ".(  -  .",
                mouth: ";.`'  .;",
                chin: "``-\"\"4",
            },
            4 => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(  u  .",
                mouth: ";.`\"  .;",
                chin: "``u\"\"4",
            },
            _ => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(     .",
                mouth: ";.`\"  .;",
                chin: "```\"\"4",
            },
        },
        Mood::Thinking => match phase {
            1 | 5 => ExpressionProfile {
                eyes: "\"-..-\"",
                snout: ".(  ?  .",
                mouth: ";.`?  .;",
                chin: "``?\"\"4",
            },
            3 | 7 => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(  o  .",
                mouth: ";.`'  .;",
                chin: "``o\"\"4",
            },
            _ => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(  -  .",
                mouth: ";.`\"  .;",
                chin: "```\"\"4",
            },
        },
        Mood::Responding => match phase {
            1 | 5 => ExpressionProfile {
                eyes: "\"^^^^\"",
                snout: ".(  O  .",
                mouth: ";.`!  .;",
                chin: "``O\"\"4",
            },
            3 | 7 => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(  U  .",
                mouth: ";.`~  .;",
                chin: "``U\"\"4",
            },
            _ => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(  v  .",
                mouth: ";.`\"  .;",
                chin: "``v\"\"4",
            },
        },
        Mood::Confused => match phase {
            1 | 5 => ExpressionProfile {
                eyes: "\"o..O\"",
                snout: ".(  ~  .",
                mouth: ";.`?  .;",
                chin: "``~\"\"4",
            },
            3 | 7 => ExpressionProfile {
                eyes: "\"-__-\"",
                snout: ".(  o  .",
                mouth: ";.`'  .;",
                chin: "``o\"\"4",
            },
            _ => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(  ?  .",
                mouth: ";.`?  .;",
                chin: "``?\"\"4",
            },
        },
        Mood::Smug => match phase {
            2 | 6 => ExpressionProfile {
                eyes: "\"-^^-\"",
                snout: ".(  u  .",
                mouth: ";.`~  .;",
                chin: "``u\"\"4",
            },
            4 => ExpressionProfile {
                eyes: "\"----\"",
                snout: ".(  -  .",
                mouth: ";.`'  .;",
                chin: "``-\"\"4",
            },
            _ => ExpressionProfile {
                eyes: "\"````\"",
                snout: ".(  v  .",
                mouth: ";.`\"  .;",
                chin: "``v\"\"4",
            },
        },
    }
}

fn replace_first(line: &mut String, from: &str, to: &str) {
    if let Some(idx) = line.find(from) {
        line.replace_range(idx..idx + from.len(), to);
    }
}

struct MotionProfile {
    line_offsets: Vec<isize>,
    sway: u16,
    bob: u16,
}

fn motion_profile(mood: &Mood, tick: u64, art_height: usize) -> MotionProfile {
    let phase = (tick % 8) as usize;
    let (tilt_pattern, sway_pattern, bob_pattern, torso_pattern) = match mood {
        Mood::Idle => (
            [0, 1, 2, 1, 0, -1, -2, -1],
            [0, 1, 1, 0, 0, 1, 1, 0],
            [0, 1, 2, 1, 0, 1, 2, 1],
            [0, 0, 1, 1, 0, 0, -1, -1],
        ),
        Mood::Thinking => (
            [1, 2, 2, 1, 0, -1, -1, 0],
            [0, 0, 1, 1, 0, 0, 1, 1],
            [0, 1, 1, 2, 1, 0, 1, 1],
            [0, 1, 1, 0, 0, -1, -1, 0],
        ),
        Mood::Responding => (
            [0, 2, 3, 1, 0, -2, -3, -1],
            [0, 1, 2, 1, 0, 1, 2, 1],
            [0, 2, 3, 1, 0, 2, 3, 1],
            [0, 1, 2, 1, 0, -1, -2, -1],
        ),
        Mood::Confused => (
            [2, -1, 3, -2, 1, -3, 2, -1],
            [1, 0, 2, 0, 1, 0, 2, 0],
            [1, 3, 0, 2, 1, 3, 0, 2],
            [1, -1, 2, -2, 1, -1, 2, -2],
        ),
        Mood::Smug => (
            [-1, 0, 1, 2, 2, 1, 0, -1],
            [0, 1, 1, 1, 0, 0, 1, 1],
            [0, 1, 1, 0, 0, 1, 1, 0],
            [0, 0, 1, 1, 1, 0, -1, -1],
        ),
    };

    let tilt = tilt_pattern[phase];
    let torso = torso_pattern[phase];
    let sway = sway_pattern[phase] as u16;
    let bob = bob_pattern[phase] as u16;
    let pivot = (art_height / 2).max(1) as isize;

    let line_offsets = (0..art_height)
        .map(|idx| {
            let idx = idx as isize;
            let head_weight = (pivot - idx).max(0);
            let body_weight = (idx - pivot / 2).max(0);
            let head_shift = tilt * head_weight / pivot.max(1);
            let body_shift = torso * body_weight / pivot.max(1);
            head_shift + body_shift
        })
        .collect();

    MotionProfile {
        line_offsets,
        sway,
        bob,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn max_line_width(frame: &str) -> usize {
        frame.lines().map(str::len).max().unwrap_or(0)
    }

    #[test]
    fn all_moods_have_frames() {
        let moods = [Mood::Idle, Mood::Thinking, Mood::Responding, Mood::Confused, Mood::Smug];
        for mood in &moods {
            assert!(!ShibaArt::frames_for(mood).is_empty(), "no frames for {:?}", mood);
        }
    }

    #[test]
    fn rendered_idle_frame_uses_wider_canvas() {
        let frame = ShibaArt::render_frame(&Mood::Idle, 0, 72, 26);
        assert!(
            max_line_width(&frame) >= 50,
            "idle frame too narrow: {} columns",
            max_line_width(&frame)
        );
    }

    #[test]
    fn rendered_frames_stay_within_requested_bounds() {
        let moods = [Mood::Idle, Mood::Thinking, Mood::Responding, Mood::Confused, Mood::Smug];
        for mood in moods {
            let rendered = ShibaArt::render_frame(&mood, 3, 72, 26);
            let height = rendered.lines().count();
            let width = max_line_width(&rendered);
            assert!(height <= 26, "rendered frame too tall for {:?}: {}", mood, height);
            assert!(width <= 72, "rendered frame too wide for {:?}: {}", mood, width);
        }
    }

    #[test]
    fn rendered_frame_moves_across_ticks() {
        let a = ShibaArt::render_frame(&Mood::Idle, 0, 72, 26);
        let b = ShibaArt::render_frame(&Mood::Idle, 2, 72, 26);
        assert_ne!(a, b);
    }

    #[test]
    fn rendered_frame_animates_facial_features_within_mood() {
        let a = ShibaArt::render_frame(&Mood::Responding, 0, 72, 26);
        let b = ShibaArt::render_frame(&Mood::Responding, 1, 72, 26);
        assert_ne!(a, b);
    }

    #[test]
    fn frame_at_wraps_around() {
        let frames = ShibaArt::frames_for(&Mood::Idle);
        let n = frames.len() as u64;
        assert_eq!(ShibaArt::frame_at(&Mood::Idle, 0), ShibaArt::frame_at(&Mood::Idle, n));
    }
}
