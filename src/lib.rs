pub mod math;

use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

slint::include_modules!();

const MAX_NUMBERS: usize = 6;
const MAX_DIGITS: usize = 12;

struct AppState {
    numbers: Vec<u64>,
    current_input: String,
    error_message: String,
}

impl AppState {
    fn new() -> Self {
        Self {
            numbers: vec![24, 36],
            current_input: String::new(),
            error_message: String::new(),
        }
    }

    fn try_commit_buffer(&mut self) -> bool {
        if self.current_input.is_empty() {
            return true;
        }
        if self.numbers.len() >= MAX_NUMBERS {
            self.error_message = format!("Máximo {MAX_NUMBERS} números a la vez.");
            return false;
        }
        match self.current_input.parse::<u64>() {
            Ok(val) if val >= 1 => {
                self.numbers.push(val);
                self.current_input.clear();
                self.error_message.clear();
                true
            }
            Ok(_) => {
                self.error_message = "Ingresa enteros positivos (mayores o iguales a 1).".into();
                false
            }
            Err(_) => {
                self.error_message = "Número demasiado grande (máximo 12 dígitos).".into();
                false
            }
        }
    }
}

fn sync_ui(window: &MainWindow, state: &AppState) {
    let number_chips: Vec<SharedString> = state
        .numbers
        .iter()
        .map(|&n| SharedString::from(math::format_number(n as u128)))
        .collect();
    window.set_numbers(ModelRc::new(VecModel::from(number_chips)));
    window.set_current_input(SharedString::from(state.current_input.as_str()));
    window.set_error_message(SharedString::from(state.error_message.as_str()));

    if state.numbers.len() < 2 {
        window.set_has_result(false);
        return;
    }

    let result = math::compute_all(&state.numbers);
    window.set_has_result(true);
    window.set_numbers_label(SharedString::from(result.numbers_label));
    window.set_mcd_value(SharedString::from(result.mcd_value));
    window.set_mcm_value(SharedString::from(result.mcm_value));
    window.set_is_coprime(result.is_coprime);

    // Método 1: Tabla simultánea
    let sim_rows: Vec<TableRowData> = result
        .simultaneous_rows
        .into_iter()
        .map(|row| {
            let vals: Vec<SharedString> = row.values.into_iter().map(SharedString::from).collect();
            TableRowData {
                step_num: SharedString::from(row.step_num),
                values: ModelRc::new(VecModel::from(vals)),
                divisor: SharedString::from(row.divisor),
                is_common: row.is_common,
                is_final: row.is_final,
                note: SharedString::from(row.note),
            }
        })
        .collect();
    window.set_simultaneous_rows(ModelRc::new(VecModel::from(sim_rows)));
    window.set_sim_mcd_formula(SharedString::from(result.sim_mcd_formula));
    window.set_sim_mcm_formula(SharedString::from(result.sim_mcm_formula));

    // Método 2: Factorización canónica
    let canonical_items: Vec<CanonicalItemData> = result
        .canonical_items
        .into_iter()
        .map(|item| CanonicalItemData {
            number: SharedString::from(item.number),
            factorization: SharedString::from(item.factorization),
            detail: SharedString::from(item.detail),
            is_prime: item.is_prime,
            is_unit: item.is_unit,
        })
        .collect();
    window.set_canonical_items(ModelRc::new(VecModel::from(canonical_items)));

    let prime_comparisons: Vec<PrimeCompareData> = result
        .prime_comparisons
        .into_iter()
        .map(|item| PrimeCompareData {
            prime: SharedString::from(item.prime),
            exponents_text: SharedString::from(item.exponents_text),
            min_exp_text: SharedString::from(item.min_exp_text),
            max_exp_text: SharedString::from(item.max_exp_text),
            in_mcd: item.in_mcd,
            mcd_term: SharedString::from(item.mcd_term),
            mcm_term: SharedString::from(item.mcm_term),
        })
        .collect();
    window.set_prime_comparisons(ModelRc::new(VecModel::from(prime_comparisons)));
    window.set_canonical_mcd_formula(SharedString::from(result.canonical_mcd_formula));
    window.set_canonical_mcm_formula(SharedString::from(result.canonical_mcm_formula));

    // Método 3: Algoritmo de Euclides
    let euclid_steps: Vec<EuclidStepData> = result
        .euclid_steps
        .into_iter()
        .map(|step| EuclidStepData {
            is_stage_header: step.is_stage_header,
            stage_title: SharedString::from(step.stage_title),
            step_label: SharedString::from(step.step_label),
            equation: SharedString::from(step.equation),
            breakdown: SharedString::from(step.breakdown),
            is_final: step.is_final,
            note: SharedString::from(step.note),
        })
        .collect();
    window.set_euclid_steps(ModelRc::new(VecModel::from(euclid_steps)));
    window.set_euclid_summary(SharedString::from(result.euclid_summary));
    window.set_euclid_lcm_formula(SharedString::from(result.euclid_lcm_formula));
    window.set_euclid_verification(SharedString::from(result.euclid_verification));
}

pub fn create_app() -> Result<MainWindow, slint::PlatformError> {
    let window = MainWindow::new()?;
    let state = Rc::new(RefCell::new(AppState::new()));

    // Cálculo inicial de demostración (24 y 36)
    sync_ui(&window, &state.borrow());

    // Pulsar dígitos en el teclado integrado
    {
        let weak = window.as_weak();
        let state = Rc::clone(&state);
        window.on_press_digit(move |digits| {
            let mut st = state.borrow_mut();
            st.error_message.clear();
            if st.numbers.len() >= MAX_NUMBERS {
                st.error_message = format!("Máximo {MAX_NUMBERS} números. Borra alguno con ×.");
            } else {
                for ch in digits.chars() {
                    if !ch.is_ascii_digit() {
                        continue;
                    }
                    if st.current_input.is_empty() && ch == '0' {
                        continue;
                    }
                    if st.current_input.len() < MAX_DIGITS {
                        st.current_input.push(ch);
                    } else {
                        st.error_message = format!("Máximo {MAX_DIGITS} dígitos por número.");
                        break;
                    }
                }
            }
            if let Some(win) = weak.upgrade() {
                sync_ui(&win, &st);
            }
        });
    }

    // Borrar dígito o último número
    {
        let weak = window.as_weak();
        let state = Rc::clone(&state);
        window.on_press_backspace(move || {
            let mut st = state.borrow_mut();
            st.error_message.clear();
            if !st.current_input.is_empty() {
                st.current_input.pop();
            } else if let Some(last) = st.numbers.pop() {
                let mut s = last.to_string();
                s.pop();
                st.current_input = s;
            }
            if let Some(win) = weak.upgrade() {
                sync_ui(&win, &st);
            }
        });
    }

    // Limpiar todo
    {
        let weak = window.as_weak();
        let state = Rc::clone(&state);
        window.on_press_clear(move || {
            let mut st = state.borrow_mut();
            st.numbers.clear();
            st.current_input.clear();
            st.error_message.clear();
            if let Some(win) = weak.upgrade() {
                win.set_keypad_open(true);
                sync_ui(&win, &st);
            }
        });
    }

    // Añadir número actual a la lista (+)
    {
        let weak = window.as_weak();
        let state = Rc::clone(&state);
        window.on_commit_number(move || {
            let mut st = state.borrow_mut();
            if st.current_input.is_empty() {
                st.error_message = "Escribe un número antes de tocar +.".into();
            } else {
                st.try_commit_buffer();
            }
            if let Some(win) = weak.upgrade() {
                sync_ui(&win, &st);
            }
        });
    }

    // Eliminar un número específico por su chip (×)
    {
        let weak = window.as_weak();
        let state = Rc::clone(&state);
        window.on_remove_number(move |idx| {
            let mut st = state.borrow_mut();
            st.error_message.clear();
            if idx >= 0 && (idx as usize) < st.numbers.len() {
                st.numbers.remove(idx as usize);
            }
            if let Some(win) = weak.upgrade() {
                if st.numbers.len() < 2 {
                    win.set_keypad_open(true);
                }
                sync_ui(&win, &st);
            }
        });
    }

    // Calcular y contraer el teclado para mostrar las guías completas
    {
        let weak = window.as_weak();
        let state = Rc::clone(&state);
        window.on_calculate(move || {
            let mut st = state.borrow_mut();
            let committed = st.try_commit_buffer();
            let ready = committed && st.numbers.len() >= 2;
            if committed && st.numbers.len() < 2 {
                st.error_message =
                    "Agrega al menos 2 números (usa + para añadir el siguiente).".into();
            }
            if let Some(win) = weak.upgrade() {
                if ready {
                    win.set_keypad_open(false);
                }
                sync_ui(&win, &st);
            }
        });
    }

    // Ejemplos rápidos de un toque
    {
        let weak = window.as_weak();
        let state = Rc::clone(&state);
        window.on_load_preset(move |preset_id| {
            let mut st = state.borrow_mut();
            st.numbers = match preset_id {
                0 => vec![24, 36],
                1 => vec![18, 24, 30],
                2 => vec![48, 180],
                3 => vec![15, 28],
                _ => vec![24, 36],
            };
            st.current_input.clear();
            st.error_message.clear();
            if let Some(win) = weak.upgrade() {
                win.set_keypad_open(false);
                sync_ui(&win, &st);
            }
        });
    }

    Ok(window)
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).unwrap();
    let window = create_app().unwrap();
    window.run().unwrap();
}
