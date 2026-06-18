use leptos::prelude::*;
use crate::components::task_card::TaskCard;

/// Renders the home page of your application.
#[component]
pub fn HomePage() -> impl IntoView {
    let tasks = expect_context::<RwSignal<Vec<String>>>();
    let selected_tasks: RwSignal<Vec<String>> = RwSignal::new(Vec::new());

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
                        view! { <TaskCard task=task tasks=tasks selected_tasks=selected_tasks /> }
                    }
                />
            </div>
        </div>
    }
}
