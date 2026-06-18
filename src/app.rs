use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment, WildcardSegment,
};
use crate::models::task::Task;
use crate::screens::home_page::HomePage;
use crate::screens::new_task::NewTask;
use crate::screens::not_found::NotFound;

#[component]
pub fn app() -> impl IntoView {
    let global_tasks: RwSignal<Vec<Task>> = RwSignal::new(vec![
    ]);
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_context(global_tasks);
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/leptos_todo_list.css" />

        // sets the document title
        <Title text="Welcome to Leptos" />

        // content for this welcome page
        <Router>
            <main>
                <div>
                    <h1>"Welcome to Leptos Todo List"</h1>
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
