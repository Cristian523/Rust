struct Vetor {   
    array: [i32; 100],  // array de inteiros com capacidade sendo 100
    length: usize,        // tamanho do array
}

fn main() {
    // Testando as funções e a struct
    
    let mut v = Vetor::new();   // cria um vetor
    v.append(2);
    v.append(5);
    v.append(3);
    v.append(-1);
    v.insert(0, 20);
    v.insert(2, 10);
    
    let v_string = v.to_string();
    println!("vetor como string:\n{}\n", v_string);
    
    if v.search(-2) {
        println!("Encontrou o elemento com o método search!");
    }
    else {
        println!("Não encontrou o elemento com o método search!");
    }
    
    v.remove(5);
    let v_string = v.to_string();
    println!("vetor como string após remover o elemento solicitado:\n{}", v_string);
    
}

impl Vetor {
    fn new() -> Self {  
        // método que cria um Vetor com todos os elementos sendo 0 e de tamanho 0
        
        Self {
            array: [0; 100],   // cria array com todos os elementos sendo 0 com a mesma capacidade sendo de 100
            length: 0,         // tamanho inicial sendo 0
        }
    }
    
    fn append(&mut self, x: i32) {  
        // Adiciona ao fim do Vetor o elemento x e ajustan o campo length
        if self.length > 100 {return;}
        
        self.array[self.length] = x; 
        self.length += 1;
    }
    
    fn insert(&mut self, posicao: usize, x: i32) {   
        // adiciona o elemento x na posicao indicada e ajusta o tamanho
        if self.length >= 100 {return;}
        
        let mut pos = posicao;  // recebe a posicao correspondente
        if  posicao >= self.length && posicao > 0 {   // se ultrapassar o tamanho do Vetor, só ajusta para a ultima posicao existente
            pos = self.length - 1;
        }
        
        for i in (pos..self.length).rev() {     // copiando todos os elementos de pos até self.length para uma posicao à direita
            self.array[i + 1] = self.array[i];
        }
        self.array[pos] = x;       // o elemento é adicionado
        self.length += 1;          // ajusta o tamanho
    }
    
    fn search(&self, x: i32) -> bool {   
        // procura um elemento em Vetor e retorna true se o encontrou e false, caso contrário
    
        for i in 0..self.length {  
            if self.array[i] == x {
                return true;
            }
        }
        false
    }
    
    fn remove(&mut self, x: i32) -> bool {  
        // procura a primeira ocorrência do elemento x em Vetor e, se encontrar, remove este elemento e ajusta o tamanho
        if self.length >= 100 {return false;}
        
        let mut posicao = 0;
        let mut encontrou = false;
        for i in 0..self.length {    // procura a primeira ocorrencia de x em Vetor e, se encontrar, variavel posicao é ajustada
            if self.array[i] == x {
                posicao = i;
                encontrou = true;
                break;
            }
        }
        if !encontrou {    // se não encontrar o elemento, retorna false
            return false;
        }
        
        for i in posicao..self.length {  // "remove" o elemento movendo os elementos uma posição à esquerda
            self.array[i] = self.array[i + 1];
        }
        self.length -= 1;    // ajusta o tamanho
        true
    }
    
    fn to_string(&self) -> String{   
        // converte o Vetor em String.
        
        let mut aux = String::from("[");  // Inicializa aux com a String representada
        if self.length > 0 {
            for i in 0..self.length {
                let numero_em_string = self.array[i].to_string();  // converte o numero para String
                aux.push_str(&numero_em_string);     // adiciona esse numero na string
                
                if i < self.length - 1 {     // só questão de formato
                    aux.push_str(", ");
                }
            }
        }
        aux.push(']');
        aux
    }
}

