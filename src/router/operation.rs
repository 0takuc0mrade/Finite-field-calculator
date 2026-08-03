#[derive(Debug)]
pub enum FiniteError{
    InvalidModulus,
    ModuleMismatch,
    NoInverse
}

#[derive(Debug)]
pub struct FieldElement{
    pub value: i128,
    pub modulus: i128,
}


impl FieldElement {
    pub fn new(value: i128, modulus: i128) -> Result<Self, FiniteError>{
        if modulus <= 1 {
            return Err(FiniteError::InvalidModulus);
        }
        Ok(Self { value, modulus })
    }

    fn ensure_same_mod(&self, other: &Self) -> Result<(), FiniteError>{
        if self.modulus != other.modulus{
            Err(FiniteError::ModuleMismatch)
        } else {
            Ok(())
        }
    }

    pub fn add(&self, other: &Self) -> Result<i128, FiniteError>{
        self.ensure_same_mod(&other)?;
        let sum = (self.value + other.value) % self.modulus;
        Ok(sum)
    }

    pub fn sub(&self, other: &Self) -> Result<i128, FiniteError>{
        self.ensure_same_mod(&other)?;
        let diff = (self.value - other.value) % self.modulus;
        Ok(diff)
    }

    pub fn euclidean_algo(&self) -> i128 {
        let mut value = self.value;
        let mut modulus = self.modulus;
        loop{
           if modulus == 0 {   
              break value.abs();
            }

            let remainder = value % modulus;

            value = modulus;
            modulus = remainder;
        }
    }

    pub fn mod_inv(&self) -> Result<i128,FiniteError>{
        let mut a = self.modulus;
        let mut b = self.value;
    
        b = b % a;

        let mut old_tee = 0;
        let mut tee = 1;

        while b != 0{
          let quotient = a / b;
          let remainder = a % b;

          let new_tee = old_tee - (quotient * tee);
          old_tee = tee;
          tee = new_tee;

          a = b;
          b = remainder;
        }

        if a != 1{
           return Err(FiniteError::NoInverse);
        }

        Ok(old_tee.rem_euclid(self.modulus))
    }

    pub fn mod_exp(&self, other: &Self) -> Result<i128, FiniteError>{
        self.ensure_same_mod(&other)?;
        let mut base = self.value % self.modulus;
        let mut exp = other.value;

        //make sure both mods are equal if not return an error

        let mut res = 1;
        let modulus = self.modulus;

        while exp > 0 {
            if exp % 2 == 1 {
                res = (res * base) % modulus;
            }
            base = (base * base) % modulus;
            exp = exp / 2;
        }

        Ok(res)

    }    
}

