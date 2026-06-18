use leptos::prelude::*;
use crate::models::task::Task;

/// Criar task
#[component]
pub fn new_task() -> impl IntoView {
    let tasks = expect_context::<RwSignal<Vec<Task>>>();
    let task_name = RwSignal::new(String::new());

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = task_name.get_untracked();
        if !name.is_empty() {
            tasks.update(|v| v.push(Task::new(name)));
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
