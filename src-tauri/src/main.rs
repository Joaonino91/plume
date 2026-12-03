// Dans la version publiée, pas de console noire à côté de Plume.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    plume_lib::run();
}
