use super::Language;
use super::fluent::text;

pub fn programmer_text(language: Language, label: &'static str) -> &'static str {
    let id = match label {
        "Memory" => "prog_memory",
        "Width" => "prog_width",
        "Bits" => "prog_bits",
        "Bitwise" => "prog_bitwise",
        "Bit Shift" => "prog_bit_shift",
        "Bit flip panel" => "prog_bit_flip_panel",
        "Arithmetic" => "prog_arithmetic",
        "Logical" => "prog_logical",
        "Rotate" => "prog_rotate",
        "Rotate through carry" => "prog_rotate_through_carry",
        "Bitwise AND" => "prog_and",
        "Bitwise OR" => "prog_or",
        "Bitwise XOR" => "prog_xor",
        "Bitwise NOT" => "prog_not",
        "Bitwise NAND" => "prog_nand",
        "Bitwise NOR" => "prog_nor",
        "Keypad" => "prog_keypad",
        "Left shift" => "prog_left_shift",
        "Right shift" => "prog_right_shift",
        "Rotate left" => "prog_rotate_left",
        "Rotate right" => "prog_rotate_right",
        "Arithmetic shift" => "prog_arithmetic_shift",
        "Logical shift" => "prog_logical_shift",
        "Rotate shift" => "prog_rotate_shift",
        "Rotate through carry shift" => "prog_rotate_through_carry_shift",
        "Memory clear" => "prog_memory_clear",
        "Memory recall" => "prog_memory_recall",
        "Memory add" => "prog_memory_add",
        "Memory subtract" => "prog_memory_subtract",
        "Memory store" => "prog_memory_store",
        "Memory list" => "prog_memory_list",
        "Clear all memory" => "prog_clear_all_memory",
        "Clear all" => "prog_clear_all",
        _ => return label,
    };
    text(language, id)
}
