use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment, WildcardSegment,
};

#[component]
pub fn app() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/rusty_llama.css" />

        // sets the document title
        <Title text="Welcome to Leptos" />

        // content for this welcome page
        <Router>
            <main>
                <Routes fallback=move || "Not found.">
                    <Route path=StaticSegment("") view=HomePage />
                    <Route path=WildcardSegment("any") view=NotFound />
                </Routes>
            </main>
        </Router>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    let tasks: Vec<String> = vec![
        String::from("task1"),
        String::from("task2"),
        String::from("task3"),
    ];
    let selected_tasks: RwSignal<Vec<String>> = RwSignal::new(Vec::new());

    let on_click = move |target: RwSignal<Vec<String>>, value: String| {
        if target.get().contains(&value) {
            target.update(|v| v.retain(|x| x != &value));
        } else {
            target.update(|v| v.push(value));
        }
    };

    view! {
        <div class="page-container">
            <h1>"Todo-List"</h1>

            // Usamos move || para que o texto seja atualizado reativamente
            <h3>{move || selected_tasks.get().join(", ")}</h3>

            <div class="tasks-container">
                {tasks
                    .into_iter()
                    .map(|task| {
                        let task_for_click = task.clone();
                        let task_for_checked = task.clone();
                        // Criamos clones específicos para os closures 'move' poderem ser donos dos valores
                        // sem interferir um no outro.

                        view! {
                            <button
                                class="task-card"
                                on:click=move |_| on_click(selected_tasks, task_for_click.clone())
                            >
                                <input
                                    type="checkbox"
                                    // Para atributos normais e texto, podemos clonar diretamente in-line
                                    id=task.clone()
                                    class="checkbox"
                                    checked=move || selected_tasks.get().contains(&task_for_checked)
                                />
                                <label for=task.clone() class="label">
                                    {task}
                                </label>
                            </button>
                        }
                    })
                    .collect_view()}
            // Essencial: transforma o iterador em elementos de interface
            </div>
        </div>
    }
}
/// 404 - Not Found
#[component]
fn not_found() -> impl IntoView {
    // set an HTTP status code 404
    // this is feature gated because it can only be done during
    // initial server-side rendering
    // if you navigate to the 404 page subsequently, the status
    // code will not be set because there is not a new HTTP request
    // to the server
    #[cfg(feature = "ssr")]
    {
        // this can be done inline because it's synchronous
        // if it were async, we'd use a server function
        let resp = expect_context::<leptos_actix::ResponseOptions>();
        resp.set_status(actix_web::http::StatusCode::NOT_FOUND);
    }

    view! { <h1>"Not Found"</h1> }
}

