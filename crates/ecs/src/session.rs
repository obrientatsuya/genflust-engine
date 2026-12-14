//! Estado de sessão explícito (§3.7): sobrevive à troca de cena e só carrega
//! valores escalares serializáveis (nunca handles/ponteiros).

use crate::PropValue;
use crate::world::World;

impl World {
    pub fn session_set(&mut self, key: &str, value: PropValue) {
        self.session.insert(key.to_string(), value);
    }

    pub fn session_get(&self, key: &str) -> Option<&PropValue> {
        self.session.get(key)
    }

    pub fn session(&self) -> &std::collections::BTreeMap<String, PropValue> {
        &self.session
    }
}
