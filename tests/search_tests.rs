use megastore_search::{Product, MegaStoreSearch};

#[test]
fn test_busca_hash_table() {
    let mut system = MegaStoreSearch::new();
    system.add_product(Product {
        id: 50,
        name: "Teclado Teste".into(),
        category: "Hardware".into(),
        price: 100.0,
    });

    // Testa se a busca por ID (Hash Table) está funcionando
    let produto = system.get_by_id(50);
    assert!(produto.is_some());
    assert_eq!(produto.unwrap().name, "Teclado Teste");
}

#[test]
fn test_recomendacao_grafo() {
    let mut system = MegaStoreSearch::new();
    system.add_product(Product { id: 1, name: "P1".into(), category: "C".into(), price: 10.0 });
    system.add_product(Product { id: 2, name: "P2".into(), category: "C".into(), price: 20.0 });
    
    // Conecta os produtos no Grafo
    system.add_relation(1, 2);
    
    // Testa se ao buscar o ID 1, ele recomenda o ID 2
    let recs = system.get_recommendations(1);
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].id, 2);
}