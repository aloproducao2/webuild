// @spec: FC-001
use demo_app::saudar;

#[test]
fn saudacao_com_nome() {
    assert_eq!(saudar("Maria"), "Olá, Maria!");
}

#[test]
fn saudacao_vazia() {
    assert_eq!(saudar("   "), "Olá!");
}
