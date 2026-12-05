#pragma once

#include <algorithm>
#include <functional>

#include "Enums/HavokVersion.h"

namespace nemesis
{
    struct Deserializer;
    struct Serializer;
    struct hkClass;
    struct hkPackfile;

    struct HavokObject
    {
    protected:
        unsigned int Signature;

    public:
        constexpr HavokObject(unsigned int signature) noexcept
            : Signature(signature)
        {
        }

        constexpr virtual ~HavokObject() = default;

        virtual const nemesis::hkClass* GetClass(nemesis::HavokVersion version) const;
        virtual void SerializeTo(nemesis::Serializer& serializer) const
            = 0;
        virtual void DeserializeFrom(nemesis::Deserializer& deserializer) = 0;

        constexpr unsigned int GetSignature() const noexcept
        {
            return Signature;
        }

        using CreationMap = UMap<std::string, std::function<nemesis::HavokObject*()>>;
        using ClassMap    = UMap<std::string, std::function<const nemesis::hkClass*(nemesis::HavokVersion)>>;

        /// Name -> factory of every registered Havok type. Built on first use (thread-safe).
        static CreationMap& GetCreationMap();
        /// Name -> hkClass getter of every registered Havok type. Built on first use (thread-safe).
        static ClassMap& GetClassMap();

        struct TypeRegistry
        {
            CreationMap Creation;
            ClassMap Classes;

            template <typename T, typename ST = nemesis::HavokObject>
            void Add(const char* name, std::function<const nemesis::hkClass*(nemesis::HavokVersion)> get_class)
            {
                Creation.insert({name, []() -> nemesis::HavokObject* { return static_cast<ST*>(new T()); }});
                Classes.insert({name, std::move(get_class)});
            }
        };

    private:
        /// Calls `RegisterHavokType` of every type. Defined in the generated HavokTypeRegistry.cpp.
        ///
        /// NOTE: Registration is explicit on purpose. Self-registration through static objects in each
        /// translation unit gets dropped by the linker when linking a static library, unless the
        /// whole archive is forced into the binary.
        static void RegisterAllTypes(TypeRegistry& registry);

        static TypeRegistry& GetRegistry();
    };
}

// Declares `static void RegisterHavokType(TypeRegistry&)` in the class body (any access section).
#define REGISTER_HAVOK_POINTER_HEADER(type) \
    friend struct nemesis::HavokObject; \
    static void RegisterHavokType(nemesis::HavokObject::TypeRegistry& registry)
#define REGISTER_HAVOK_POINTER_HEADER_2(type, type2) \
    friend struct nemesis::HavokObject; \
    static void RegisterHavokType(nemesis::HavokObject::TypeRegistry& registry)

// Defines `RegisterHavokType`. Every type defined with this macro must be listed in
// src/Havok/Base/HavokTypeRegistry.cpp (regenerate it with `python Nemesis_Havok/tools/gen_type_registry.py`).
#define REGISTER_HAVOK_POINTER_SOURCE(type, get_class) \
    void nemesis::type::RegisterHavokType(nemesis::HavokObject::TypeRegistry& registry) \
    { \
        registry.Add<nemesis::type>(#type, get_class); \
    } \
    static_assert(true)
#define REGISTER_HAVOK_POINTER_SOURCE_2(type, type2, get_class) \
    void nemesis::type::RegisterHavokType(nemesis::HavokObject::TypeRegistry& registry) \
    { \
        registry.Add<nemesis::type, nemesis::type2>(#type, get_class); \
    } \
    static_assert(true)
