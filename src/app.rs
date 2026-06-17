use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment, WildcardSegment,
};


#[component]
pub fn app() -> impl IntoView {
    let global_tasks: RwSignal<Vec<String>> = RwSignal::new(vec![
    ]);
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_context(global_tasks);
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
                <div>
                    <h1>"Welcome to Rusty Llama"</h1>
                    <div class="menu-buttons-container">
                        <a href="/">
                            <button>"Show tasks"</button>
                        </a>
                        <a href="/new_task">
                            <button>"Add Task"</button>
                        </a>
                    </div>
                </div>
                <Routes fallback=move || "Not found.">
                    <Route path=StaticSegment("") view=HomePage />
                    <Route path=StaticSegment("new_task") view=NewTask />
                    <Route path=WildcardSegment("any") view=NotFound />
                </Routes>
            </main>
        </Router>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    let tasks = expect_context::<RwSignal<Vec<String>>>();
    let selected_tasks: RwSignal<Vec<String>> = RwSignal::new(Vec::new());

    let on_check_task = move |target: RwSignal<Vec<String>>, value: String| {
        if target.get().contains(&value) {
            target.update(|v| v.retain(|x| x != &value));
        } else {
            target.update(|v| v.push(value));
        }
    };

    let on_delete_task = move |target: RwSignal<Vec<String>>, value: String| {
        target.update(|v| v.retain(|x| x != &value));
    };

    view! {
        <div class="page-container">
            <h1>"Todo-List"</h1>

            <div class="tasks-container">
                // 2. O componente <For /> é OBRIGATÓRIO para listas reativas.
                // Ele garante que se você adicionar a "task4", apenas o botão
                // da task4 será renderizado, em vez de recriar os botões 1, 2 e 3.
                <For
                    // each: O iterador reativo que o <For /> vai observar
                    each=move || tasks.get()

                    // key: Uma chave única para o Leptos rastrear cada item (como no React).
                    // Aqui usamos a própria string da tarefa.
                    key=|task| task.clone()

                    // children: O que desenhar para CADA item da lista
                    children=move |task| {
                        let task_for_click = task.clone();
                        let task_for_delete = task.clone();
                        let task_for_checked = task.clone();
                        let task_for_id = task.clone();
                        let task_for_label = task.clone();
                        let task_for_text = task.clone();
                        view! {
                            <div class="task-card">
                                <button
                                    class="task-card-content"
                                    on:click=move |_| on_check_task(
                                        selected_tasks,
                                        task_for_click.clone(),
                                    )
                                >
                                    <input
                                        type="checkbox"
                                        id=task_for_id
                                        class="checkbox"
                                        checked=move || {
                                            selected_tasks.with(|t| t.contains(&task_for_checked))
                                        }
                                    />
                                    <label for=task_for_label>{task_for_text}</label>
                                </button>
                                <button
                                    id="delete-btn"
                                    on:click=move |_| {
                                        on_delete_task(tasks, task_for_delete.clone())
                                    }
                                >
                                    <svg
                                        xmlns="http://www.w3.org/2000/svg"
                                        width="20"
                                        height="20"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        // Herda o vermelho (#ef4444) do botão
                                        stroke="currentColor"
                                        stroke-width="2"
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                    >
                                        <path d="M3 6h18"></path>
                                        <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path>
                                        <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path>
                                        <line x1="10" x2="10" y1="11" y2="17"></line>
                                        <line x1="14" x2="14" y1="11" y2="17"></line>
                                    </svg>
                                </button>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}
/// Criar task
#[component]
fn new_task() -> impl IntoView {
    let tasks = expect_context::<RwSignal<Vec<String>>>();
    let task_name = RwSignal::new(String::new());

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = task_name.get_untracked();
        if !name.is_empty() {
            tasks.update(|v| v.push(name));
            task_name.set(String::new());
        }
    };

    view! {
        <div>
            <h1>"New task!"</h1>
            <form on:submit=on_submit>
                <div class="input-container">
                    <label>"Nome da task"</label>
                    <input
                        type="text"
                        name="task"
                        prop:value=task_name
                        on:input=move |ev| task_name.set(event_target_value(&ev))
                    />
                </div>
                <button type="submit">"Adicionar"</button>
            </form>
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
