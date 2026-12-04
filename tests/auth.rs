use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/projects").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_and_register_pages_render(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");
}

#[laravel::test]
async fn people_can_register_and_are_logged_in(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated();

    app.assert_database_has("users", json!({ "email": "ada@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn registration_rejects_a_taken_email_and_mismatched_passwords(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Someone"),
            ("email", "taken@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.delete("/logout")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected_without_revealing_which_part_was_wrong(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .assert_redirect();
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn responses_carry_security_headers(app: Application) {
    app.get("/login")
        .await
        .assert_header("x-frame-options", "DENY")
        .assert_header("x-content-type-options", "nosniff");
}
