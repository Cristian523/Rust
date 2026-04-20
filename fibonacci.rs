fn main() {
    let result = fibonacci(10);   // calcula o fibonacci de um numero
    println!("{}", result);    // macro println! que imprime o resultado obtido
    
    // resultado esperado: 55
}

fn fibonacci(n: usize) -> usize {  // função que calcula como retorno um número não negativo representando o fibonacci de um inteiro não negativo n passado como parâmetro
    let mut result = 0;   // variável que armazenará o resultado
    if n == 0 {
        result = 0;   // fibonacci de 0
    }
    else if n == 1 {
        result = 1;    // finonacci de 1
    }
    else {
        // aqui calculará o fibonacci para um n >= 2
        let mut penultimo = 1;     // representa inicialmente o fibonacci de 1
        let mut antepenultimo = 0;  // representa inicialmente o fibonacci de 0
        
        for _i in 2..n+1 {
            result = penultimo + antepenultimo;   // aqui calcula o fibonacci de n >= 2
            antepenultimo = penultimo;  // altera o antepenultimo para receber o penultimo
            penultimo = result;  // agora o penultimo recebe o atual fibonacci de n que, para a próxima passada do for, permanecerá sendo o penultimo resultado.
        }
    }
    
    result     // retorna o fibinacci calculado
}
