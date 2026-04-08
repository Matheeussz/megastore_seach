Sistema de Busca Otimizado para Catálogo de
Produtos-MegaStore

Este projeto consiste em um sistema de busca e recomendação de alta performance desenvolvido para o catálogo da MegaStore. A solução utiliza estruturas de dados avançadas na linguagem Rust para garantir buscas em tempo constante e recomendações baseadas em relacionamentos.

Descrição do Projeto
O sistema resolve o problema de lentidão e imprecisão nas buscas da plataforma de e-commerce da MegaStore. Através da implementação de uma Tabela Hash para o inventário e um Grafo para o sistema de recomendações, conseguimos entregar resultados instantâneos mesmo em catálogos com milhões de itens.

Tecnologias Utilizadas
Linguagem: Rust (v1.84+)

Gerenciador de Pacotes: Cargo

Principais Estruturas: std::collections::HashMap (Tabela Hash) e Listas de Adjacência (Grafos).

Instruções de Execução
Como compilar e executar o sistema:

No terminal, dentro da pasta do projeto, utilize o comando:

cargo run

Como executar os testes:

Para garantir a integridade das buscas e recomendações, execute os testes unitários e de integração com:

cargo test

Exemplos de Uso

Ao iniciar o sistema, ele realiza automaticamente:

A indexação de produtos (ex: Notebook, Mouse, Monitor).

A criação de vínculos entre produtos (relação de compra casada).

A busca por um ID específico com retorno imediato de informações e produtos correlacionados.

Arquitetura do Sistema

O sistema é dividido em dois módulos principais:

Módulo de Inventário: Utiliza uma Tabela Hash para armazenar os produtos, onde a chave é o ID do produto, permitindo busca O(1).

Módulo de Recomendação: Utiliza uma estrutura de Grafo onde cada produto é um vértice e as recomendações são arestas que conectam itens frequentemente comprados juntos.

Algoritmos e Estruturas de Dados

Tabelas Hash: Escolhida pela eficiência no acesso direto, eliminando a necessidade de varredura completa do catálogo.

Grafos: Permitem mapear de forma escalável a rede de interesses dos clientes, facilitando a implementação de algoritmos de sugestão.

Desempenho e Escalabilidade

A implementação em Rust remove a necessidade de um Garbage Collector, o que reduz pausas inesperadas no sistema. A complexidade de busca O(1) garante que a velocidade de resposta será a mesma, independentemente de a loja ter 100 ou 1 milhão de produtos cadastrados.