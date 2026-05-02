use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Data, DeriveInput, Fields, parse_macro_input};

use syn::LitStr;

fn get_rename(attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        if attr.path().is_ident("field_iter") {
            let mut rename: Option<String> = None;

            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename") {
                    let value: LitStr = meta.value()?.parse()?;
                    rename = Some(value.value());
                }
                Ok(())
            });

            if rename.is_some() {
                return rename;
            }
        }
    }
    None
}

#[proc_macro_derive(UniformIter, attributes(field_iter))]
pub fn derive_uniform_iter(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = input.ident;

    let fields = match input.data {
        Data::Struct(data) => match data.fields {
            Fields::Named(fields) => fields.named,
            _ => panic!("UniformIter only supports named fields"),
        },
        _ => panic!("UniformIter only works on structs"),
    };

    let mut field_idents = Vec::new();
    let mut field_names = Vec::new();
    let raw_field_names: Vec<_> = fields
        .iter()
        .map(|f| {
            let ident = f.ident.as_ref().unwrap();
            syn::LitStr::new(&ident.to_string(), ident.span())
        })
        .collect();
    for f in &fields {
        let ident = f.ident.as_ref().unwrap();
        field_idents.push(ident);

        let rename = get_rename(&f.attrs);
        let name_str = rename.unwrap_or_else(|| ident.to_string());

        field_names.push(LitStr::new(&name_str, ident.span()));
    }
    let str_name = syn::Ident::new(&format!("{}Monomorph", name), name.span());

    let field_type = &fields.first().unwrap().ty;
    let setters = field_idents
        .iter()
        .zip(raw_field_names.iter())
        .map(|(ident, name)| {
            quote! {
                #name => {
                    target.#ident = value;
                    Ok(())
                }
            }
        });
    let expanded = quote! {
        impl #name {
            pub fn iter(&self) -> impl Iterator<Item = String>
            where
                #field_type: std::fmt::Display
            {
                [
                    #( self.#field_idents.to_string() ),*
                ].into_iter()
            }

            pub fn iter_named_fields(&self) -> impl Iterator<Item = (&'static str, &'static str, String)>
            where
                #field_type: std::fmt::Display
            {
                [
                    #( (#field_names, #raw_field_names, self.#field_idents.to_string()) ),*
                ].into_iter()
            }
            pub fn iter_only_fields() -> impl Iterator<Item = (&'static str, &'static str)>
            where
                #field_type: std::fmt::Display
            {
                [
                    #( (#field_names, #raw_field_names) ),*
                ].into_iter()
            }
            pub fn set_from_str(target: &mut #str_name, field: &str, value: #field_type) -> anyhow::Result<()> {
                match field {
                    #( #setters, )*
                    _ => anyhow::bail!("Unknown field"),
                }
            }

        }

        #[derive(Default)]
        struct #str_name {
            #(#field_idents: String),*
        }

         impl #str_name {
            pub fn iter(&self) -> impl Iterator<Item = String>
            where
                #field_type: std::fmt::Display
            {
                [
                    #( self.#field_idents.to_string() ),*
                ].into_iter()
            }

            pub fn iter_named_fields(&self) -> impl Iterator<Item = (&'static str, &'static str, String)>
            where
                #field_type: std::fmt::Display
            {
                [
                    #( (#field_names, #raw_field_names, self.#field_idents.to_string()) ),*
                ].into_iter()
            }
            pub fn iter_only_fields() -> impl Iterator<Item = (&'static str, &'static str)>
            where
                #field_type: std::fmt::Display
            {
                [
                    #( (#field_names, #raw_field_names) ),*
                ].into_iter()
            }
        }
    };

    TokenStream::from(expanded)
}
