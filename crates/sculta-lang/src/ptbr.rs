//! Forja3D (Kovantu): aliases PT-BR da linguagem pipe.
//!
//! Tradução lexical conservadora, antes do parser original:
//! - identificador de chamada só traduz se o próximo caractere útil for `(`;
//! - palavra-chave nomeada só traduz dentro de parênteses e seguida de `=`;
//! - seletor semântico só traduz dentro de parênteses;
//! - strings e comentários nunca são tocados.
//! Assim `caixa = box(1,1,1)` (variável chamada "caixa") continua válido e
//! scripts Sculta originais passam intactos.

/// (alias PT-BR, nome original) para primitivas e operações chamadas com `(...)`.
pub const PTBR_CALL_ALIASES: &[(&str, &str)] = &[
    // primitivas
    ("caixa", "box"),
    ("cilindro", "cyl"),
    ("esfera", "sphere"),
    ("icosfera", "icosphere"),
    ("toro", "torus"),
    ("tubo", "tube"),
    ("cano", "pipe"),
    ("engrenagem", "gear"),
    ("rosca", "thread"),
    ("texto3d", "text3d"),
    ("folha", "sheet"),
    ("importar", "load"),
    ("unidades", "units"),
    ("apagar", "del"),
    ("desfazer", "undo"),
    ("salvar_ponto", "checkpoint"),
    ("voltar_ponto", "rollback"),
    ("folga", "clearance"),
    ("secao", "section"),
    ("seção", "section"),
    ("caracteristicas", "features"),
    ("características", "features"),
    // operações de pipe
    ("mover", "move"),
    ("girar", "rot"),
    ("escala", "scale"),
    ("escalar", "scale"),
    ("unir", "add"),
    ("somar", "add"),
    ("subtrair", "cut"),
    ("furo", "cut"),
    ("furar", "cut"),
    ("cortar", "cut"),
    ("intersectar", "intersect"),
    ("intersecao", "intersect"),
    ("interseção", "intersect"),
    ("chanfro", "bevel"),
    ("chanfrar", "bevel"),
    ("casca", "shell"),
    ("oco", "shell"),
    ("espelhar", "mirror"),
    ("padrao_linear", "pattern_linear"),
    ("padrão_linear", "pattern_linear"),
    ("padrao_radial", "pattern_radial"),
    ("padrão_radial", "pattern_radial"),
    ("cor", "color"),
    ("alinhar", "align"),
    ("sobre", "on"),
    ("suavizar", "smooth"),
    ("subdividir", "subsurf"),
    ("extrudar", "extrude"),
    ("dizimar", "decimate"),
    ("solidificar", "solidify"),
    ("deformar", "deform"),
    ("remalhar", "remesh"),
];

/// (alias PT-BR, nome original) para argumentos nomeados (`nome=valor`).
pub const PTBR_KWARG_ALIASES: &[(&str, &str)] = &[
    ("altura", "height"),
    ("largura", "width"),
    ("profundidade", "depth"),
    ("raio", "radius"),
    ("segmentos", "segments"),
    ("eixo", "axis"),
    ("centro", "center"),
    ("parede", "wall"),
    ("espessura", "thickness"),
    ("cor", "color"),
    ("em", "at"),
    ("faces", "faces"),
    ("abrir_topo", "open_top"),
];

/// (alias PT-BR, nome original) para seletores semânticos sem parênteses.
pub const PTBR_SELECTOR_ALIASES: &[(&str, &str)] = &[
    ("topo", "top"),
    ("fundo", "bottom"),
    ("laterais", "sides"),
    ("verticais", "vertical"),
    ("aro_topo", "top_rim"),
    ("aro_fundo", "bottom_rim"),
    ("aro_externo", "outer_rim"),
    ("todos", "all"),
    ("todas", "all"),
];

fn lookup(table: &'static [(&'static str, &'static str)], name: &str) -> Option<&'static str> {
    table.iter().find(|(a, _)| *a == name).map(|(_, v)| *v)
}

/// Todos os aliases de chamada (para sugestão "did you mean" em erros).
pub fn ptbr_call_names() -> Vec<&'static str> {
    PTBR_CALL_ALIASES.iter().map(|(a, _)| *a).collect()
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}
fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Traduz aliases PT-BR para os nomes originais. Sem alias, devolve o texto igual.
pub fn traduzir_ptbr(src: &str) -> String {
    // Caminho rápido: nenhum alias presente como substring.
    if !PTBR_CALL_ALIASES
        .iter()
        .chain(PTBR_KWARG_ALIASES)
        .chain(PTBR_SELECTOR_ALIASES)
        .any(|(a, _)| src.contains(a))
    {
        return src.to_string();
    }
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let mut depth: i32 = 0;
    while i < chars.len() {
        let c = chars[i];
        // comentário até o fim da linha
        if c == '#' {
            while i < chars.len() && chars[i] != '\n' {
                out.push(chars[i]);
                i += 1;
            }
            continue;
        }
        // string entre aspas duplas ou simples
        if c == '"' || c == '\'' {
            let quote = c;
            out.push(c);
            i += 1;
            while i < chars.len() {
                out.push(chars[i]);
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    out.push(chars[i]);
                } else if chars[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == '(' || c == '[' {
            depth += 1;
        } else if c == ')' || c == ']' {
            depth -= 1;
        }
        if is_ident_start(c) {
            let start = i;
            while i < chars.len() && is_ident_char(chars[i]) {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            // próximo caractere útil
            let mut j = i;
            while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t') {
                j += 1;
            }
            let next = chars.get(j).copied();
            let translated = if next == Some('(') {
                lookup(PTBR_CALL_ALIASES, &name)
            } else if depth > 0 && next == Some('=') && chars.get(j + 1) != Some(&'=') {
                lookup(PTBR_KWARG_ALIASES, &name)
            } else if depth > 0 {
                lookup(PTBR_SELECTOR_ALIASES, &name)
            } else {
                None
            };
            out.push_str(translated.unwrap_or(&name));
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::traduzir_ptbr;

    #[test]
    fn traduz_chamadas_e_ops() {
        let src = "flange = caixa(4,2,0.4) | furo(cilindro(0.5,1)) | mover(1,0,0)";
        assert_eq!(
            traduzir_ptbr(src),
            "flange = box(4,2,0.4) | cut(cyl(0.5,1)) | move(1,0,0)"
        );
    }

    #[test]
    fn nao_toca_variavel_string_nem_comentario() {
        let src = "caixa = box(1,1,1) # caixa(9,9,9)\nnome = \"caixa(2,2,2)\"";
        assert_eq!(traduzir_ptbr(src), src);
    }

    #[test]
    fn seletor_e_kwarg() {
        let src = "p = caixa(2,2,2) | chanfro(verticais, 0.1) | casca(espessura=0.2)";
        assert_eq!(
            traduzir_ptbr(src),
            "p = box(2,2,2) | bevel(vertical, 0.1) | shell(thickness=0.2)"
        );
    }

    #[test]
    fn original_intacto() {
        let src = "a = box(4,2,0.4) | cut(cyl(0.5,1), at=[(0,0,0)])";
        assert_eq!(traduzir_ptbr(src), src);
    }
}
