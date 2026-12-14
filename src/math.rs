use std::collections::BTreeMap;

/// Fila de la tabla de descomposición simultánea en factores primos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimultaneousRow {
    pub step_num: String,
    pub values: Vec<String>,
    pub divisor: String,
    pub is_common: bool,
    pub is_final: bool,
    pub note: String,
}

/// Factorización canónica de un número individual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalItem {
    pub number: String,
    pub factorization: String,
    pub detail: String,
    pub is_prime: bool,
    pub is_unit: bool,
}

/// Comparación exponente a exponente para un factor primo dado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimeCompareItem {
    pub prime: String,
    pub exponents_text: String,
    pub min_exp_text: String,
    pub max_exp_text: String,
    pub in_mcd: bool,
    pub mcd_term: String,
    pub mcm_term: String,
}

/// Paso (o encabezado de etapa) del Algoritmo de Euclides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EuclidStepItem {
    pub is_stage_header: bool,
    pub stage_title: String,
    pub step_label: String,
    pub equation: String,
    pub breakdown: String,
    pub is_final: bool,
    pub note: String,
}

/// Resultado completo con los tres métodos paso a paso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalculationResult {
    pub numbers_label: String,
    pub mcd_value: String,
    pub mcm_value: String,
    pub is_coprime: bool,
    pub mcm_overflowed: bool,
    pub simultaneous_rows: Vec<SimultaneousRow>,
    pub sim_mcd_formula: String,
    pub sim_mcm_formula: String,
    pub canonical_items: Vec<CanonicalItem>,
    pub prime_comparisons: Vec<PrimeCompareItem>,
    pub canonical_mcd_formula: String,
    pub canonical_mcm_formula: String,
    pub euclid_steps: Vec<EuclidStepItem>,
    pub euclid_summary: String,
    pub euclid_lcm_formula: String,
    pub euclid_verification: String,
}

/// Formatea un entero grande con espacios cada 3 dígitos (ej. 1 234 567).
pub fn format_number(n: u128) -> String {
    let s = n.to_string();
    let len = s.len();
    if len <= 3 {
        return s;
    }
    let mut out = String::with_capacity(len + len / 3);
    for (idx, ch) in s.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

/// Convierte un exponente entero positivo en superíndice Unicode (omitiendo el 1).
pub fn to_superscript(exp: u32) -> String {
    if exp <= 1 {
        return String::new();
    }
    exp.to_string()
        .chars()
        .map(|c| match c {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            _ => c,
        })
        .collect()
}

/// Formatea una potencia prima como `p` (si exp == 1) o `pᵉ` (si exp > 1).
pub fn format_power(prime: u64, exp: u32) -> String {
    if exp == 0 {
        return "1".to_string();
    }
    if exp == 1 {
        format_number(prime as u128)
    } else {
        format!("{}{}", format_number(prime as u128), to_superscript(exp))
    }
}

/// Formatea una lista ordenada de factores `(primo, exponente)` como `2³ × 3 × 5²`.
pub fn format_factorization(factors: &[(u64, u32)]) -> String {
    if factors.is_empty() {
        return "1".to_string();
    }
    factors
        .iter()
        .map(|&(p, e)| format_power(p, e))
        .collect::<Vec<_>>()
        .join(" × ")
}

/// Devuelve el menor factor primo de `n` para `n >= 2`, usando rueda 6k ± 1.
pub fn smallest_prime_factor(n: u64) -> u64 {
    debug_assert!(n >= 2);
    if n.is_multiple_of(2) {
        return 2;
    }
    if n.is_multiple_of(3) {
        return 3;
    }
    let limit = n.isqrt();
    let mut d: u64 = 5;
    while d <= limit {
        if n.is_multiple_of(d) {
            return d;
        }
        let d2 = d + 2;
        if d2 <= limit && n.is_multiple_of(d2) {
            return d2;
        }
        d += 6;
    }
    n
}

/// Descomposición canónica en factores primos de `n >= 1`.
pub fn factorize(mut n: u64) -> Vec<(u64, u32)> {
    let mut factors = Vec::new();
    while n > 1 {
        let p = smallest_prime_factor(n);
        let mut exp = 0;
        while n.is_multiple_of(p) {
            n /= p;
            exp += 1;
        }
        factors.push((p, exp));
    }
    factors
}

/// Máximo común divisor con el Algoritmo de Euclides.
pub fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Mínimo común múltiplo seguro contra desbordamiento en `u128`.
pub fn lcm_checked(a: u128, b: u128) -> Option<u128> {
    if a == 0 || b == 0 {
        return Some(0);
    }
    let g = gcd_u128(a, b);
    (a / g).checked_mul(b)
}

/// Comprime una lista ordenada de primos repetidos en `(primo, exponente)`.
fn compress_primes(primes: &[u64]) -> Vec<(u64, u32)> {
    let mut map: BTreeMap<u64, u32> = BTreeMap::new();
    for &p in primes {
        *map.entry(p).or_insert(0) += 1;
    }
    map.into_iter().collect()
}

/// Formatea el producto expandido y compacto de factores primos (evitando cadenas gigantes).
fn format_prime_product_summary(primes: &[u64], final_value: &str, empty_msg: &str) -> String {
    if primes.is_empty() {
        return empty_msg.to_string();
    }
    let compressed = compress_primes(primes);
    let compact = format_factorization(&compressed);

    if primes.len() <= 8 {
        let expanded = primes
            .iter()
            .map(|&p| format_number(p as u128))
            .collect::<Vec<_>>()
            .join(" × ");
        if expanded == compact {
            format!("{expanded} = {final_value}")
        } else {
            format!("{expanded} = {compact} = {final_value}")
        }
    } else {
        format!("{compact} = {final_value}")
    }
}

/// Ejecuta el cálculo completo de MCM y MCD con los tres métodos paso a paso.
/// Requiere al menos 2 números enteros positivos (`>= 1`).
pub fn compute_all(numbers: &[u64]) -> CalculationResult {
    debug_assert!(numbers.len() >= 2);
    debug_assert!(numbers.iter().all(|&n| n >= 1));

    let numbers_label = numbers
        .iter()
        .map(|&n| format_number(n as u128))
        .collect::<Vec<_>>()
        .join(", ");

    // 1. Cálculo exacto de MCD y MCM
    let mut mcd: u128 = numbers[0] as u128;
    let mut mcm: Option<u128> = Some(numbers[0] as u128);
    for &n in &numbers[1..] {
        let val = n as u128;
        mcd = gcd_u128(mcd, val);
        mcm = mcm.and_then(|acc| lcm_checked(acc, val));
    }

    let is_coprime = mcd == 1;
    let mcm_overflowed = mcm.is_none();
    let mcd_value = format_number(mcd);
    let mcm_value = match mcm {
        Some(v) => format_number(v),
        None => "Muy grande (> 10³⁸)".to_string(),
    };

    // 2. Método 1: Tabla de descomposición simultánea
    let mut current: Vec<u64> = numbers.to_vec();
    let mut simultaneous_rows: Vec<SimultaneousRow> = Vec::new();
    let mut common_primes: Vec<u64> = Vec::new();
    let mut all_primes: Vec<u64> = Vec::new();
    let mut step_idx: usize = 1;

    while current.iter().any(|&x| x > 1) {
        let p = current
            .iter()
            .filter(|&&x| x > 1)
            .map(|&x| smallest_prime_factor(x))
            .min()
            .expect("al menos un número es mayor que 1");

        let divides_all = current.iter().all(|&x| x.is_multiple_of(p));
        let row_values: Vec<String> = current
            .iter()
            .map(|&x| format_number(x as u128))
            .collect();

        let mut divided_desc: Vec<String> = Vec::new();
        let mut unchanged_count: usize = 0;

        for x in &mut current {
            if (*x).is_multiple_of(p) {
                let prev = *x;
                *x /= p;
                divided_desc.push(format!(
                    "{}÷{}={}",
                    format_number(prev as u128),
                    format_number(p as u128),
                    format_number(*x as u128)
                ));
            } else {
                unchanged_count += 1;
            }
        }

        let note = if divides_all {
            format!(
                "Divide a todos ({}) · cuenta para MCD y MCM",
                divided_desc.join(", ")
            )
        } else if unchanged_count == 1 {
            format!(
                "Divide a {} (1 número baja igual) · solo MCM",
                divided_desc.join(", ")
            )
        } else {
            format!(
                "Divide a {} ({unchanged_count} bajan igual) · solo MCM",
                divided_desc.join(", ")
            )
        };

        if divides_all {
            common_primes.push(p);
        }
        all_primes.push(p);

        simultaneous_rows.push(SimultaneousRow {
            step_num: step_idx.to_string(),
            values: row_values,
            divisor: format_number(p as u128),
            is_common: divides_all,
            is_final: false,
            note,
        });

        step_idx += 1;
    }

    // Fila final [1, 1, ..., 1]
    simultaneous_rows.push(SimultaneousRow {
        step_num: String::new(),
        values: current.iter().map(|&x| format_number(x as u128)).collect(),
        divisor: String::new(),
        is_common: false,
        is_final: true,
        note: "Todos llegaron a 1 · descomposición completa".to_string(),
    });

    let sim_mcd_formula = format_prime_product_summary(
        &common_primes,
        &mcd_value,
        "1 (no hay factores primos comunes · PESI)",
    );
    let sim_mcm_formula = format_prime_product_summary(
        &all_primes,
        &mcm_value,
        "1 (todos los números son 1)",
    );

    // 3. Método 2: Factorización canónica individual y comparación de exponentes
    let mut factorizations: Vec<Vec<(u64, u32)>> = Vec::with_capacity(numbers.len());
    let mut canonical_items: Vec<CanonicalItem> = Vec::with_capacity(numbers.len());
    let mut all_distinct_primes: BTreeMap<u64, Vec<u32>> = BTreeMap::new();

    for &n in numbers {
        let facs = factorize(n);
        let is_unit = n == 1;
        let is_prime = facs.len() == 1 && facs[0] == (n, 1);
        let detail = if is_unit {
            "Unidad (sin factores primos)".to_string()
        } else if is_prime {
            "Número primo".to_string()
        } else {
            let distinct = facs.len();
            if distinct == 1 {
                "Potencia de primo".to_string()
            } else {
                format!("{distinct} factores primos distintos")
            }
        };

        canonical_items.push(CanonicalItem {
            number: format_number(n as u128),
            factorization: format_factorization(&facs),
            detail,
            is_prime,
            is_unit,
        });

        for &(p, _) in &facs {
            all_distinct_primes.entry(p).or_default();
        }
        factorizations.push(facs);
    }

    // Llenar exponentes por cada primo distinto en cada número
    for (&p, exps) in &mut all_distinct_primes {
        for facs in &factorizations {
            let e = facs
                .iter()
                .find(|&&(fp, _)| fp == p)
                .map(|&(_, fe)| fe)
                .unwrap_or(0);
            exps.push(e);
        }
    }

    let mut prime_comparisons: Vec<PrimeCompareItem> = Vec::new();
    let mut canonical_mcd_terms: Vec<(u64, u32)> = Vec::new();
    let mut canonical_mcm_terms: Vec<(u64, u32)> = Vec::new();

    for (&p, exps) in &all_distinct_primes {
        let min_e = *exps.iter().min().unwrap_or(&0);
        let max_e = *exps.iter().max().unwrap_or(&0);
        let in_mcd = min_e > 0;

        let exponents_text = numbers
            .iter()
            .zip(exps.iter())
            .map(|(&n, &e)| {
                if e == 0 {
                    format!("{}: no tiene", format_number(n as u128))
                } else {
                    format!("{}: {}", format_number(n as u128), format_power(p, e))
                }
            })
            .collect::<Vec<_>>()
            .join("  ·  ");

        let min_exp_text = if in_mcd {
            format!("Menor exp: {min_e} ({})", format_power(p, min_e))
        } else {
            "No común (exp 0)".to_string()
        };

        let max_exp_text = format!("Mayor exp: {max_e} ({})", format_power(p, max_e));

        let mcd_term = if in_mcd {
            canonical_mcd_terms.push((p, min_e));
            format_power(p, min_e)
        } else {
            "—".to_string()
        };

        canonical_mcm_terms.push((p, max_e));
        let mcm_term = format_power(p, max_e);

        prime_comparisons.push(PrimeCompareItem {
            prime: format_number(p as u128),
            exponents_text,
            min_exp_text,
            max_exp_text,
            in_mcd,
            mcd_term,
            mcm_term,
        });
    }

    let canonical_mcd_formula = if canonical_mcd_terms.is_empty() {
        "1 (no hay primos presentes en todos los números)".to_string()
    } else {
        format!(
            "{} = {mcd_value}",
            format_factorization(&canonical_mcd_terms)
        )
    };

    let canonical_mcm_formula = if canonical_mcm_terms.is_empty() {
        "1".to_string()
    } else {
        format!(
            "{} = {mcm_value}",
            format_factorization(&canonical_mcm_terms)
        )
    };

    // 4. Método 3: Algoritmo de Euclides (divisiones sucesivas)
    let mut euclid_steps: Vec<EuclidStepItem> = Vec::new();
    let multi_stage = numbers.len() > 2;
    let mut running_gcd: u128 = numbers[0] as u128;

    for (stage_idx, &next_num) in numbers.iter().skip(1).enumerate() {
        let next_val = next_num as u128;
        let (mut a, mut b) = if running_gcd >= next_val {
            (running_gcd, next_val)
        } else {
            (next_val, running_gcd)
        };

        if multi_stage {
            euclid_steps.push(EuclidStepItem {
                is_stage_header: true,
                stage_title: format!(
                    "Etapa {}: MCD({}, {})",
                    stage_idx + 1,
                    format_number(running_gcd),
                    format_number(next_val)
                ),
                step_label: String::new(),
                equation: String::new(),
                breakdown: String::new(),
                is_final: false,
                note: String::new(),
            });
        }

        let mut local_step: usize = 1;
        loop {
            let q = a / b;
            let r = a % b;
            let is_final = r == 0;
            let equation = format!(
                "{} = {} × {} + {}",
                format_number(a),
                format_number(b),
                format_number(q),
                format_number(r)
            );
            let breakdown = format!(
                "Dividendo {}  ·  Divisor {}  ·  Cociente {}  ·  Residuo {}",
                format_number(a),
                format_number(b),
                format_number(q),
                format_number(r)
            );
            let note = if is_final {
                if !multi_stage || stage_idx + 2 == numbers.len() {
                    format!(
                        "Residuo 0 · El último divisor ({}) es el MCD final",
                        format_number(b)
                    )
                } else {
                    format!(
                        "Residuo 0 · MCD parcial = {}, se continúa con el siguiente número",
                        format_number(b)
                    )
                }
            } else {
                format!(
                    "Ahora dividimos {} entre el residuo {}",
                    format_number(b),
                    format_number(r)
                )
            };

            euclid_steps.push(EuclidStepItem {
                is_stage_header: false,
                stage_title: String::new(),
                step_label: format!("Paso {local_step}"),
                equation,
                breakdown,
                is_final,
                note,
            });

            if is_final {
                running_gcd = b;
                break;
            }
            a = b;
            b = r;
            local_step += 1;
        }
    }

    let euclid_summary = if multi_stage {
        format!(
            "Por asociatividad del MCD, aplicamos Euclides en cadena: MCD({numbers_label}) = {mcd_value}."
        )
    } else {
        format!("Al llegar a residuo 0, el último divisor exacto es MCD({numbers_label}) = {mcd_value}.")
    };

    let (euclid_lcm_formula, euclid_verification) = if numbers.len() == 2 {
        let a = numbers[0] as u128;
        let b = numbers[1] as u128;
        let product = a.checked_mul(b);
        let lcm_text = match (product, mcm) {
            (Some(prod), Some(m)) => format!(
                "MCM({}, {}) = ({} × {}) ÷ {} = {} ÷ {} = {}",
                format_number(a),
                format_number(b),
                format_number(a),
                format_number(b),
                format_number(mcd),
                format_number(prod),
                format_number(mcd),
                format_number(m)
            ),
            (None, Some(m)) => format!(
                "MCM({}, {}) = ({} ÷ {}) × {} = {}",
                format_number(a),
                format_number(b),
                format_number(a),
                format_number(mcd),
                format_number(b),
                format_number(m)
            ),
            _ => "El producto excede el límite de 128 bits.".to_string(),
        };
        let verify_text = match (product, mcm) {
            (Some(prod), Some(m)) => format!(
                "Verificación: MCD × MCM = {} × {} = {} = {} × {}",
                format_number(mcd),
                format_number(m),
                format_number(prod),
                format_number(a),
                format_number(b)
            ),
            _ => "Propiedad: para dos números, MCD(a, b) × MCM(a, b) = a × b.".to_string(),
        };
        (lcm_text, verify_text)
    } else {
        let mut chain_parts: Vec<String> = Vec::new();
        let mut acc: Option<u128> = Some(numbers[0] as u128);
        for &n in &numbers[1..] {
            if let Some(prev) = acc {
                let next_val = n as u128;
                let pair_gcd = gcd_u128(prev, next_val);
                let next_lcm = lcm_checked(prev, next_val);
                if let Some(res) = next_lcm {
                    chain_parts.push(format!(
                        "MCM({}, {}) = ({} ÷ {}) × {} = {}",
                        format_number(prev),
                        format_number(next_val),
                        format_number(prev),
                        format_number(pair_gcd),
                        format_number(next_val),
                        format_number(res)
                    ));
                } else {
                    chain_parts.push("Desbordamiento en paso intermedio".to_string());
                }
                acc = next_lcm;
            }
        }
        (
            chain_parts.join("\n"),
            "Para 3 o más números, MCM(a, b, c) = MCM(MCM(a, b), c) paso a paso.".to_string(),
        )
    };

    CalculationResult {
        numbers_label,
        mcd_value,
        mcm_value,
        is_coprime,
        mcm_overflowed,
        simultaneous_rows,
        sim_mcd_formula,
        sim_mcm_formula,
        canonical_items,
        prime_comparisons,
        canonical_mcd_formula,
        canonical_mcm_formula,
        euclid_steps,
        euclid_summary,
        euclid_lcm_formula,
        euclid_verification,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_invariants(nums: &[u64], expected_mcd: u128, expected_mcm: u128) {
        let res = compute_all(nums);
        assert_eq!(res.mcd_value, format_number(expected_mcd));
        assert_eq!(res.mcm_value, format_number(expected_mcm));
        assert_eq!(res.is_coprime, expected_mcd == 1);
        assert!(!res.mcm_overflowed);

        // Verificar que la tabla simultánea multiplica exactamente al MCD (comunes) y MCM (todos)
        let mut common_prod: u128 = 1;
        let mut all_prod: u128 = 1;
        for row in &res.simultaneous_rows {
            if !row.is_final {
                let p: u128 = row.divisor.replace(' ', "").parse().unwrap();
                all_prod *= p;
                if row.is_common {
                    common_prod *= p;
                }
            } else {
                assert!(row.values.iter().all(|v| v == "1"));
            }
        }
        assert_eq!(common_prod, expected_mcd, "MCD por tabla simultánea");
        assert_eq!(all_prod, expected_mcm, "MCM por tabla simultánea");

        // Verificar que el último paso de Euclides termina con residuo 0
        let last_euclid = res.euclid_steps.last().unwrap();
        assert!(last_euclid.is_final);
        assert!(last_euclid.equation.ends_with("+ 0"));
    }

    #[test]
    fn test_classic_pair() {
        assert_invariants(&[24, 36], 12, 72);
    }

    #[test]
    fn test_three_numbers() {
        assert_invariants(&[18, 24, 30], 6, 360);
        assert_invariants(&[12, 18, 24, 36], 6, 72);
    }

    #[test]
    fn test_coprime_pesi() {
        assert_invariants(&[15, 28], 1, 420);
        assert_invariants(&[8, 9, 25], 1, 1800);
    }

    #[test]
    fn test_with_unit() {
        assert_invariants(&[1, 12], 1, 12);
        assert_invariants(&[1, 1], 1, 1);
        assert_invariants(&[1, 6, 9], 1, 18);
    }

    #[test]
    fn test_identical_and_primes() {
        assert_invariants(&[42, 42], 42, 42);
        assert_invariants(&[97, 101], 1, 9797);
    }

    #[test]
    fn test_large_primes_fast() {
        let p1 = 999_999_937u64;
        let p2 = 999_999_929u64;
        assert_invariants(&[p1, p2], 1, (p1 as u128) * (p2 as u128));
    }

    #[test]
    fn test_formatting() {
        assert_eq!(format_number(72), "72");
        assert_eq!(format_number(1234567), "1 234 567");
        assert_eq!(format_factorization(&factorize(360)), "2³ × 3² × 5");
        assert_eq!(format_factorization(&factorize(1)), "1");
    }
}
