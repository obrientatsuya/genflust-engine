//! Banner ASCII do dono (29/12/2026) e linha de uso do CLI.
//! Puro (sem I/O em teste): banner so com espaco, `-`, `.` e `:`, largura <= 77 colunas,
//! sem espaco a direita. `engine --help`/`help`/`-h` = banner + uso em stdout (exit 0);
//! `engine banner` = so o banner em stdout (exit 0); sem comando = banner + erro de uso em
//! stderr com exit 2 e stdout vazio (contrato de erro inalterado).

pub(crate) const USAGE: &str = "engine <run|state|log|replay|filmstrip|ascii|profile|bench|diff|check|screenshot|test|cycle|new|snapshot|api|eval|dev|rewind|playtest|why|plugin|map|status|resume|docs|examples|search|telemetry|mcp|live|assets|art|scaffold|edit|record|build|board|banner|help> [flags] [args]";

pub(crate) const BANNER: &str = r#"
                                                     :
                                         -
                                         -          -
                                                   -
                        -            ---------            -

                              -------.-------.-------
                           ---.---------------------..--
                        -------------------------- ----:---
                     :--:----------------------------::---:--.
                    ------------------------- -----...---------
                  --.---------------------- ----- ..----------:--
                 ------------------------ ------   -----  --------
                -----------------------:------    -----------------
               -:---------------------------     -----------------:-
       --     -----------------------------     -- ------------------
             ---------------------- ------     --:--------------------
             - ------------------- -----      :-:------------------- -

            ----------------.---- -----       - -----------------------
            --------------------------       --------------------------
            -.-------------.---------        - ----------------------.-
      --    -.----------------- ----        ------------------------- -    --
            -.--------------------          -------------------------.-
            ---------------------           - :--- --------------------
            --------------------            -------:-------------------
             - --------------               ------ ----------------- -

             -----------------       -      ----:---------------------
              -------------------   --       ------------------------     --
               -:--------.--------   :        --------------------:-
                ------------------      ---------------------------
                 -----------------   -----------------------------
                  --.------------- ---------------------------:--
                    --------------:----------------------------
                     :------------------------------------:--:
                        -----------------------------------
                           ---.---------------------.---
                              ------:.-------.:------
                        -            ---------            -
                               -
                              -          -
                                         -

                             :"#;

/// `engine --help` / `-h` / `help`: banner + linha de uso no stdout, exit 0.
pub(crate) fn print_help() {
    println!("{BANNER}");
    println!();
    println!("{USAGE}");
}

/// `engine banner`: so a arte no stdout, exit 0.
pub(crate) fn print_banner() {
    println!("{BANNER}");
}

#[cfg(test)]
mod tests {
    use super::BANNER;

    #[test]
    fn banner_is_ascii_without_trailing_spaces_and_fits_the_terminal() {
        let lines: Vec<&str> = BANNER.lines().collect();
        assert!(lines.len() >= 40, "banner tem {} linhas", lines.len());
        for line in &lines {
            assert!(line.is_ascii(), "banner so ASCII: {line:?}");
            assert!(
                line.chars().all(|c| matches!(c, ' ' | '-' | '.' | ':')),
                "banner so com espaco, -, . e : : {line:?}"
            );
            assert_eq!(
                *line,
                line.trim_end(),
                "banner sem espaco a direita: {line:?}"
            );
            assert!(line.chars().count() <= 77, "banner <= 77 colunas: {line:?}");
        }
        assert!(BANNER.contains("------.-------.-------"));
    }
}
