use leptos::prelude::*;
use uuid::Uuid;
use crate::components::task_card::TaskCard;
use crate::models::task::Task;

/// Renders the home page of your application.
#[component]
pub fn home_page() -> impl IntoView {
    let tasks = expect_context::<RwSignal<Vec<Task>>>();
    let selected_tasks: RwSignal<Vec<Uuid>> = RwSignal::new(Vec::new());

    view! {
        <div class="page-container">
            <h1>"Todo-List"</h1>

            <div class="tasks-container">
                <For
                    each=move || tasks.get()

                    key=|task| task.id().clone()

                    children=move |task| {
                        view! { <TaskCard task=task tasks=tasks selected_tasks=selected_tasks /> }
                    }
                />
            </div>
        </div>
    }
}
