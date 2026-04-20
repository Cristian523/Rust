fn main() {
    let result = mdc(24, 36);  // cria uma variavel que recebe o resultado do mdc entre 36 e 24
    println!("{result}");      // chama a macro println! para imprimir o resultado do inteiro result.

    // retorno esperado a ser impresso: 12
}

fn mdc(a: u32, b: u32) -> u32 {  // declaração da função que possui parâmetros a, b inteiros e retorno sendo um inteiro, todos os três sendo inteiros não negativos e de 32 bits
    
    let mut dividendo = a;   // criação de variável auxilar que representa o dividendo
    let mut divisor = b;   // criação de variável auxilar que representa o divisor
    
    if divisor > dividendo {    // quero que o dividendo seja maior ou igual a divisor. Caso contrário, troco a ordem.
        let aux = divisor;
        divisor = dividendo;
        dividendo = aux;
    }
    
    while divisor > 0 {  // enquanto tivermos um divisor (que representa o divisor) maior que 0
        let resto = dividendo % divisor;    // calcula o resto
        dividendo = divisor;    // dividendo recebe o conteudo do divisor
        divisor = resto;   // divisor recebe o conteudo do resto
    }
    
    dividendo     // uma vez ter acabado o loop acima, o resultado é o dividendo que restou. Logo estou retornando o dividendo aqui
}
