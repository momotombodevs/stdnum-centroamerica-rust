use laravel::testing::prelude::*;

#[laravel::test]
async fn the_form_renders(app: Application) {
    app.get("/registrations/create")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Registrations/Create");
}

#[laravel::test]
async fn valid_documents_are_accepted(app: Application) {
    app.post("/registrations")
        .form([
            ("cedula", "0012510750012s"),
            ("ruc", "J0310000000001"),
            ("nit", "576937K"),
        ])
        .await
        .assert_redirect()
        .assert_valid(&[]);
}

#[laravel::test]
async fn only_the_cedula_is_required(app: Application) {
    app.post("/registrations")
        .form([("cedula", ""), ("ruc", ""), ("nit", "")])
        .await
        .assert_invalid_messages(&[("cedula", "Escriba la cédula.")])
        .assert_valid(&["ruc", "nit"]);
}

#[laravel::test]
async fn each_invalid_document_explains_the_reason(app: Application) {
    app.post("/registrations")
        .form([("cedula", "001-251075-0012A"), ("ruc", "0000300766011M"), ("nit", "CF")])
        .await
        .assert_invalid_messages(&[
            ("cedula", "El dígito de control de cédula no coincide."),
            ("ruc", "El RUC no puede iniciar con cuatro ceros."),
            ("nit", "El campo NIT no tiene el formato de NIT de Guatemala."),
        ]);
}
