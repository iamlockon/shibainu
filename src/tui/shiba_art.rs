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
        let lines = visible_lines(frame);
        let art_width = lines.iter().map(|line| line.len()).max().unwrap_or(0);
        let art_height = lines.len();

        let width = width as usize;
        let height = height as usize;
        let base_left = width.saturating_sub(art_width) / 2;
        let base_top = height.saturating_sub(art_height) / 2;

        let horizontal_swing = match tick % 8 {
            0 => 0,
            1 => 1,
            2 => 2,
            3 => 1,
            4 => 0,
            5 => 1,
            6 => 2,
            _ => 1,
        };
        let vertical_bob = match tick % 6 {
            0 | 3 => 0,
            1 | 4 => 1,
            _ => 2,
        };

        let left = (base_left + horizontal_swing).min(width.saturating_sub(art_width));
        let top = (base_top + vertical_bob).min(height.saturating_sub(art_height));

        let mut rendered = String::new();
        for _ in 0..top {
            rendered.push('\n');
        }
        for (idx, line) in lines.iter().enumerate() {
            rendered.push_str(&" ".repeat(left));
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
    fn frame_at_wraps_around() {
        let frames = ShibaArt::frames_for(&Mood::Idle);
        let n = frames.len() as u64;
        assert_eq!(ShibaArt::frame_at(&Mood::Idle, 0), ShibaArt::frame_at(&Mood::Idle, n));
    }
}
