mod operation;

pub use operation::{FieldElement, FiniteError};

pub enum Operate{
    Add(FieldElement, FieldElement),
    Subtract(FieldElement, FieldElement),
    Gcd(FieldElement),
    Inverse(FieldElement),
    Exp(FieldElement, FieldElement)
}

pub fn route(operate: Operate) -> Result<i128, FiniteError>{
    match operate {
        Operate::Add(x,y ) => {
            let op1 = FieldElement::new(x.value, x.modulus)?;
            let op2 = FieldElement::new(y.value, y.modulus)?;

            op1.add(&op2)
        },

        Operate::Subtract(x,y ) => {
            let op1 = FieldElement::new(x.value, x.modulus)?;
            let op2 = FieldElement::new(y.value, y.modulus)?;

            op1.sub(&op2)
        },

        Operate::Gcd(x) => {
            let op = FieldElement::new(x.value, x.modulus)?;
            Ok(op.euclidean_algo())
        },

        Operate::Inverse(x) => {
            let op = FieldElement::new(x.value, x.modulus)?;
            op.mod_inv()
        },

        Operate::Exp(x, y ) => {
            let op1 = FieldElement::new(x.value, x.modulus)?;
            let op2 = FieldElement::new(y.value, y.modulus)?;

            op1.mod_exp(&op2)
        }
    }
}