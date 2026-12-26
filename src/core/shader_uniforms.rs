use crate::core::TrackValue;

pub(crate) struct ShaderUniforms(pub(crate) Vec<(String, Option<TrackValue>)>);

impl ShaderUniforms {
    pub(crate) fn get(&self, name: &str) -> Option<&Option<TrackValue>> {
        self.0
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }
}
