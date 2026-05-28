// Services layer: REGRAS DE NEGÓCIO PURAS.
// Não tocam SQL diretamente — sempre via Repository.

pub mod score_calculator;
pub mod review_scheduler;
pub mod cycle_engine;
pub mod stats;
pub mod io_data;
