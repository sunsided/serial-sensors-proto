extern crate proc_macro;

use darling::ast::Fields;
use darling::{FromDeriveInput, FromMeta, FromVariant};
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use std::collections::HashSet;
use syn::{parse_macro_input, DeriveInput, Field, Path, Type};

#[derive(Debug, FromMeta)]
struct SensorAttributes {
    id: u8,
    data: Path,
    components: u8,
}

#[derive(Debug, FromVariant)]
#[darling(attributes(sensor))]
struct Version1DataVariant {
    ident: syn::Ident,
    fields: Fields<Field>,
    #[darling(flatten)]
    sensor: SensorAttributes,
}

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(sensor), supports(enum_newtype))]
struct Version1Data {
    ident: syn::Ident,
    data: darling::ast::Data<Version1DataVariant, darling::util::Ignored>,
}

#[proc_macro_derive(SerialSensors, attributes(sensor))]
pub fn derive_serial_sensors(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let version1_data = Version1Data::from_derive_input(&input).expect("Failed to parse input");

    let name = &version1_data.ident;

    let mut sensor_match_arms = Vec::new();
    let mut field_match_arms = Vec::new();
    let mut num_components_match_arms = Vec::new();
    let mut from_impls = Vec::new();
    let mut serialize_match_arms = Vec::new();
    let mut deserialize_match_arms = Vec::new();
    let mut components_lookup_match_arms = Vec::new();
    let mut sensor_ids_variants = Vec::new();

    let mut sensor_types = HashSet::new();
    let mut duplicate_error = None;

    if let darling::ast::Data::Enum(variants) = &version1_data.data {
        for variant in variants {
            let variant_name = &variant.ident;
            let sensor_type = &variant.sensor.id;
            let field_type = &variant.sensor.data;
            let num_components = variant.sensor.components;

            let variant_name_str = variant_name.to_string();

            if !sensor_types.insert(sensor_type) {
                duplicate_error = Some(quote! {
                    compile_error!(concat!("Duplicate sensor type found (", #sensor_type, ") at ", #variant_name_str));
                });
                break;
            }

            // Extract the type of the variant's field
            let variant_field_type = &variant.fields.fields[0].ty;

            from_impls.push(quote! {
                impl crate::CompileTimeTypeInformation for #variant_field_type {
                    const TYPE_ID: u8 = #sensor_type;
                    const VALUE_TYPE: crate::ValueType = #field_type;
                    const NUM_COMPONENTS: u8 = #num_components;
                }

                impl core::convert::From< #variant_field_type > for #name {
                    fn from(value: #variant_field_type) -> #name {
                        #name :: #variant_name ( value )
                    }
                }

                impl TryFrom< #name > for #variant_field_type {
                    type Error = ();

                    fn try_from(value: #name) -> Result<#variant_field_type, Self::Error> {
                        match value {
                            #name :: #variant_name (value) => Ok(value),
                            _ => Err(())
                        }
                    }
                }
            });

            sensor_match_arms.push(quote! {
                #name::#variant_name(_) => #sensor_type,
            });

            field_match_arms.push(quote! {
                #name::#variant_name(_) => #field_type,
            });

            num_components_match_arms.push(quote! {
                #name::#variant_name(_) => #num_components,
            });

            serialize_match_arms.push(quote! {
                #name::#variant_name(value) => tuple.serialize_element(value)?,
            });

            deserialize_match_arms.push(quote! {
                (#sensor_type, #field_type) => seq
                    .next_element::<#variant_field_type>()?
                    .map(#name :: #variant_name)
                    .ok_or_else(|| ::serde::de::Error::invalid_length(2, &self)),
            });

            components_lookup_match_arms.push(quote! {
                (#sensor_type, #field_type) => Ok(#num_components),
            });

            let upper_variant = format_ident!("{}", variant_name.to_string().to_uppercase());

            let type_name_str = name.to_string();
            let name = quote! { concat!{ "[`", #type_name_str, "::", #variant_name_str, "`]" } };
            sensor_ids_variants.push(quote! {
                /// [`SensorId`] const for the
                #[doc = #name ]
                /// type.
                pub const #upper_variant : SensorId = SensorId(0x00, #sensor_type, #field_type);
            });
        }
    }

    let expanded = if let Some(error) = duplicate_error {
        error
    } else {
        quote! {
            impl #name {
                /// Provides the sensor type ID.
                pub const fn sensor_type_id(&self) -> u8 {
                    match self {
                        #( #sensor_match_arms )*
                    }
                }

                /// Provides the value type.
                pub const fn value_type(&self) -> crate::ValueType {
                    match self {
                        #( #field_match_arms )*
                    }
                }

                /// Provides the number of components of the data type.
                pub const fn num_components(&self) -> u8 {
                    match self {
                        #( #num_components_match_arms )*
                    }
                }

                /// Provides the number of components of the data type.
                pub const fn components(sensor_id: u8, value_type: crate::ValueType) -> Result<u8, crate::ComponentLookupError> {
                    match (sensor_id, value_type) {
                        #( #components_lookup_match_arms )*
                        _ => Err(ComponentLookupError::UnknownType)
                    }
                }
            }

            impl crate::RuntimeTypeInformation for #name {
                fn sensor_type_id(&self) -> u8 {
                    match self {
                        #( #sensor_match_arms )*
                    }
                }

                fn value_type(&self) -> crate::ValueType {
                    match self {
                        #( #field_match_arms )*
                    }
                }

                fn num_components(&self) -> u8 {
                    match self {
                        #( #num_components_match_arms )*
                    }
                }
            }

            /// Provides generic [`SensorId`] implementations.
            pub struct SensorIds;

            impl SensorIds {
                #( #sensor_ids_variants )*
            }

            #( #from_impls )*

            impl ::serde::Serialize for #name {
                fn serialize<__S: ::serde::Serializer>(
                    &self,
                    serializer: __S,
                ) -> core::result::Result<__S::Ok, __S::Error> {
                    use ::serde::ser::SerializeTuple;
                    // don't encode the component count; sensor ID and type are enough
                    let mut tuple = serializer.serialize_tuple(3)?;
                    tuple.serialize_element(&self.sensor_type_id())?;
                    tuple.serialize_element(&self.value_type())?;
                    match self {
                        #( #serialize_match_arms )*
                    }
                    tuple.end()
                }
            }

            impl<'de> ::serde::Deserialize<'de> for #name {
                fn deserialize<__D: ::serde::Deserializer<'de>>(
                    deserializer: __D,
                ) -> core::result::Result<Self, __D::Error> {
                    /// Reads the sensor type ID and value type, then the matching reading.
                    struct __Visitor;

                    impl<'de> ::serde::de::Visitor<'de> for __Visitor {
                        type Value = #name;

                        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                            formatter.write_str("a sensor type ID, a value type and a reading")
                        }

                        fn visit_seq<__A: ::serde::de::SeqAccess<'de>>(
                            self,
                            mut seq: __A,
                        ) -> core::result::Result<#name, __A::Error> {
                            let type_id: u8 = seq
                                .next_element()?
                                .ok_or_else(|| ::serde::de::Error::invalid_length(0, &self))?;
                            let value_type: crate::ValueType = seq
                                .next_element()?
                                .ok_or_else(|| ::serde::de::Error::invalid_length(1, &self))?;
                            match (type_id, value_type) {
                                #( #deserialize_match_arms )*
                                _ => Err(::serde::de::Error::custom("An unknown combination of type ID and value type was detected")),
                            }
                        }
                    }

                    deserializer.deserialize_tuple(3, __Visitor)
                }
            }
        }
    };

    TokenStream::from(expanded)
}

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(sensor), supports(struct_newtype))]
struct SensorDataType {
    ident: syn::Ident,
    data: darling::ast::Data<darling::util::Ignored, Type>,
}

#[proc_macro_derive(SensorDataType)]
pub fn derive_sensor_data_type(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let data = SensorDataType::from_derive_input(&input).expect("Failed to parse input");

    let name = &data.ident;
    let expanded = if let darling::ast::Data::Struct(fields) = &data.data {
        let field = &fields.fields[0];
        quote! {
            impl #name {
                /// Constructs a new instance of the [`#name`] type.
                #[must_use]
                pub const fn new(value: #field) -> Self {
                    Self(value)
                }

                /// Returns a reference to the inner value.
                #[must_use]
                pub fn inner(&self) -> &#field {
                    &self.0
                }

                /// Consumes self and returns the contained value.
                #[must_use]
                pub const fn into_inner(self) -> #field {
                    self.0
                }
            }

            impl core::convert::AsRef<#field> for #name {
                fn as_ref(&self) -> &#field {
                    &self.0
                }
            }

            impl core::convert::AsMut<#field> for #name {
                fn as_mut(&mut self) -> &mut #field {
                    &mut self.0
                }
            }

            impl core::ops::Deref for #name {
                type Target = #field;

                fn deref(&self) -> &Self::Target {
                    &self.0
                }
            }

            impl core::ops::DerefMut for #name {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    &mut self.0
                }
            }

            impl From<#name> for #field {
                fn from(value: #name) -> #field {
                    value.0
                }
            }

            impl From<#field> for #name {
                fn from(value: #field) -> #name {
                    #name(value)
                }
            }

            impl TryFrom<crate::versions::Version1DataFrame> for #name {
                type Error = ();

                #[inline]
                fn try_from(value: crate::versions::Version1DataFrame) -> Result<Self, Self::Error> {
                    value.value.try_into()
                }
            }

            impl TryFrom<crate::VersionedDataFrame<crate::versions::Version1, crate::versions::Version1DataFrame>> for #name {
                type Error = ();

                #[inline]
                fn try_from(value: crate::VersionedDataFrame<crate::versions::Version1, crate::versions::Version1DataFrame>) -> Result<Self, Self::Error> {
                    value.data.value.try_into()
                }
            }
        }
    } else {
        quote! {}
    };

    TokenStream::from(expanded)
}
