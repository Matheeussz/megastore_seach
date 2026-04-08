use std::collections::HashMap;

/// Estrutura que representa um produto no catálogo da MegaStore
#[derive(Debug, Clone)]
pub struct Product {
    pub id: u32,
    pub name: String,
    pub category: String,
    pub price: f64,
}

/// O Sistema de Busca Otimizado
pub struct MegaStoreSearch {
    // TABELA HASH: Garante busca por ID em tempo O(1)
    pub inventory: HashMap<u32, Product>,
    // GRAFO: Lista de adjacência para recomendações (ID -> Lista de IDs relacionados)
    pub recommendations: HashMap<u32, Vec<u32>>,
}

impl MegaStoreSearch {
    pub fn new() -> Self {
        Self {
            inventory: HashMap::new(),
            recommendations: HashMap::new(),
        }
    }

    /// Adiciona um produto ao inventário (Indexação na Tabela Hash)
    pub fn add_product(&mut self, product: Product) {
        self.inventory.insert(product.id, product);
    }

    /// Realiza a busca rápida pelo ID
    pub fn get_by_id(&self, id: u32) -> Option<&Product> {
        self.inventory.get(&id)
    }

    /// Implementa uma aresta no Grafo (Relaciona dois produtos)
    pub fn add_relation(&mut self, id1: u32, id2: u32) {
        self.recommendations.entry(id1).or_insert(vec![]).push(id2);
        self.recommendations.entry(id2).or_insert(vec![]).push(id1);
    }

    /// Retorna os produtos recomendados baseados no Grafo
    pub fn get_recommendations(&self, id: u32) -> Vec<&Product> {
        if let Some(related_ids) = self.recommendations.get(&id) {
            related_ids.iter()
                .filter_map(|&rid| self.inventory.get(&rid))
                .collect()
        } else {
            vec![]
        }
    }
}