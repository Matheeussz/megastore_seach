// Importa o que criamos na biblioteca
use megastore_search::{Product, MegaStoreSearch};

fn main() {
    let mut system = MegaStoreSearch::new();

    // --- PASSO 1: Indexação (Tabela Hash) ---
    system.add_product(Product {
        id: 1,
        name: "Notebook Dell Inspiron".into(),
        category: "Eletrônicos".into(),
        price: 4500.0,
    });
    system.add_product(Product {
        id: 2,
        name: "Mouse Sem Fio Logitech".into(),
        category: "Acessórios".into(),
        price: 120.0,
    });
    system.add_product(Product {
        id: 3,
        name: "Monitor LG 29' UltraWide".into(),
        category: "Eletrônicos".into(),
        price: 1300.0,
    });

    // --- PASSO 2: Criando Vínculos (Grafo) ---
    // Quem olha o notebook (1), recebe indicação do mouse (2) e monitor (3)
    system.add_relation(1, 2);
    system.add_relation(1, 3);

    // --- PASSO 3: Simulação de Busca ---
    println!("=== MEGSTORE SEARCH SYSTEM ===");
    let search_id = 1;

    match system.get_by_id(search_id) {
        Some(product) => {
            println!("Produto Encontrado: {} | Preço: R${:.2}", product.name, product.price);
            
            // --- PASSO 4: Recomendações ---
            let recs = system.get_recommendations(search_id);
            if !recs.is_empty() {
                println!("\nQuem comprou este item também se interessou por:");
                for r in recs {
                    println!(" > {} (R${:.2})", r.name, r.price);
                }
            }
        },
        None => println!("Erro: Produto com ID {} não encontrado.", search_id),
    }
}